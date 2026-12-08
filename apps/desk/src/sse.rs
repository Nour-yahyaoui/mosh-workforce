//! Incremental SSE decoding. Keep incomplete UTF-8 as bytes until a line is complete.
#[derive(Default)]
pub struct Decoder {
    line: Vec<u8>,
    data: Vec<String>,
}

impl Decoder {
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<String>, String> {
        let mut events = Vec::new();
        for &byte in bytes {
            if byte == b'\n' {
                self.consume_line(&mut events)?;
            } else {
                self.line.push(byte);
            }
        }
        Ok(events)
    }

    fn consume_line(&mut self, events: &mut Vec<String>) -> Result<(), String> {
        let raw = std::mem::take(&mut self.line);
        let line = std::str::from_utf8(&raw).map_err(|e| format!("Invalid SSE UTF-8: {e}"))?;
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            self.dispatch(events);
        } else if let Some(value) = line.strip_prefix("data:") {
            self.data.push(value.strip_prefix(' ').unwrap_or(value).to_string());
        }
        Ok(())
    }

    fn dispatch(&mut self, events: &mut Vec<String>) {
        if !self.data.is_empty() {
            events.push(self.data.join("\n"));
            self.data.clear();
        }
    }

    pub fn finish(&mut self) -> Result<Vec<String>, String> {
        let mut events = Vec::new();
        if !self.line.is_empty() {
            self.consume_line(&mut events)?;
        }
        self.dispatch(&mut events);
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_utf8_crlf_multiple_events_and_final_line() {
        let text = ": heartbeat\r\ndata: {\"word\":\"مرحبا 🌍 café\"}\r\n\r\ndata:one\ndata: two\n\ndata: [DONE]";
        for chunk_size in 1..=text.len() {
            let mut decoder = Decoder::default();
            let mut events = Vec::new();
            for chunk in text.as_bytes().chunks(chunk_size) {
                events.extend(decoder.push(chunk).unwrap());
            }
            events.extend(decoder.finish().unwrap());
            assert_eq!(events, vec!["{\"word\":\"مرحبا 🌍 café\"}", "one\ntwo", "[DONE]"]);
        }
    }

    #[test]
    fn long_stream_has_no_text_limit() {
        let expected = "Long answer مرحبا 🌍\n".repeat(10_000);
        let input = format!("data: {}\n\n", serde_json::json!({"word": expected}));
        let mut decoder = Decoder::default();
        let mut events = Vec::new();
        for bytes in input.as_bytes().chunks(17) {
            events.extend(decoder.push(bytes).unwrap());
        }
        assert_eq!(events.len(), 1);
        let parsed: serde_json::Value = serde_json::from_str(&events[0]).unwrap();
        assert_eq!(parsed["word"], expected);
    }
}
