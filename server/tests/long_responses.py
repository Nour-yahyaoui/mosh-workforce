"""Offline regression: real brain + desk binaries, controlled OpenAI-compatible SSE.
Run after release builds: python3 server/tests/long_responses.py
"""
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = Path(__file__).resolve().parents[2]
LONG_TEXT = "A detailed answer — مرحبا 🌍 café.\n" * 5000


class Model(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert body["max_completion_tokens"] == 16384, body
        messages = body["messages"]
        prompt = " ".join(m["content"] for m in messages)
        continued = messages[-1]["content"].startswith("Continue exactly")
        text = "THE END." if continued else LONG_TEXT
        reason = "stop" if continued else "length"
        if "OUTPUT_LIMIT" in prompt:
            text, reason = "limit chunk. ", "length"
        if "INTERRUPT_ME" in prompt:
            text = "Partial answer kept intact."
        if not body["stream"]:
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({"choices": [{"message": {"content": text}, "finish_reason": reason}]}).encode())
            return
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()

        def event(value):
            wire = ("data: " + json.dumps(value, ensure_ascii=False) + "\r\n\r\n").encode()
            # Chunk across UTF-8 boundaries and CRLF delimiters.
            for offset in range(0, len(wire), 113):
                self.wfile.write(wire[offset:offset + 113])
            self.wfile.flush()

        event({"choices": [{"delta": {"content": text}}]})
        if "INTERRUPT_ME" in prompt:
            return  # Unexpected EOF: must not be reported as done.
        if "SLOW_REPLY" in prompt and not continued:
            # Reproduce the former 60-second overall desk timeout while keeping
            # the upstream stream active. No external API or real key is used.
            for _ in range(31):
                time.sleep(2)
                self.wfile.write(b": still generating\r\n\r\n")
                self.wfile.flush()
        event({"choices": [{"delta": {}, "finish_reason": reason}]})
        self.wfile.write(b"data: [DONE]\r\n\r\n")
        self.wfile.flush()


def port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def request(base, path, body=None):
    req = urllib.request.Request(base + path, data=json.dumps(body).encode() if body is not None else None,
                                 headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=120) as response:
        return response.read().decode()


def events(raw):
    return [json.loads(line[6:]) for line in raw.splitlines() if line.startswith("data: ")]


def verify(raw, interrupted=False):
    parsed = events(raw)
    text = "".join(ev["word"] for ev in parsed if ev["type"] == "word")
    assert parsed[-1]["type"] == ("error" if interrupted else "done"), parsed[-1]
    if interrupted:
        assert not any(ev["type"] == "done" for ev in parsed)
    assert text == ("Partial answer kept intact." if interrupted else LONG_TEXT + "THE END."), (len(text), text[-100:])
    return text


def main():
    model = ThreadingHTTPServer(("127.0.0.1", 0), Model)
    threading.Thread(target=model.serve_forever, daemon=True).start()
    brain_port, desk_port = port(), port()
    brain, desk = f"http://127.0.0.1:{brain_port}", f"http://127.0.0.1:{desk_port}"
    processes = []
    logs = []
    try:
        with tempfile.TemporaryDirectory() as tmp:
            env = {**os.environ, "PORT": str(brain_port), "DATABASE_URL": "",
                   "GROQ_BASE_URL": f"http://127.0.0.1:{model.server_port}/chat/completions",
                   "GROQ_API_KEY_1": "offline-fixture", "GROQ_MAX_COMPLETION_TOKENS": "16384",
                   "MOSH_DESK_PORT": str(desk_port), "MOSH_BRAIN_URL": brain,
                   "MOSH_DESK_DATA_DIR": f"{tmp}/data", "MOSH_AGENTS_DIR": f"{tmp}/agents",
                   "FILES_DIR": f"{tmp}/files"}
            for crate in ["server", "mosh-desk"]:
                log = open(f"/tmp/{crate}-long-response.log", "w+")
                logs.append(log)
                binary = "mosh-brain" if crate == "server" else crate
                processes.append(subprocess.Popen([str(ROOT / crate / "target/release" / binary)], env=env,
                                                   cwd=ROOT, stdout=log, stderr=subprocess.STDOUT))
            for base, health in [(brain, "/api/health"), (desk, "/health")]:
                for _ in range(60):
                    try:
                        request(base, health)
                        break
                    except OSError:
                        time.sleep(0.5)
                else:
                    raise AssertionError(f"{base} failed to start")

            # Streaming and non-streaming continuations retain every character.
            verify(request(brain, "/api/chat", {"message": "LONG_REPLY"}))
            agent = json.loads(request(brain, "/api/agents/writer", {"input": "LONG_REPLY"}))
            assert agent["reply"] == LONG_TEXT + "THE END."
            verify(request(brain, "/api/chat", {"message": "INTERRUPT_ME"}), interrupted=True)
            capped = events(request(brain, "/api/chat", {"message": "OUTPUT_LIMIT"}))
            assert capped[-1]["type"] == "error", capped[-1]
            assert "".join(ev["word"] for ev in capped if ev["type"] == "word") == "limit chunk. " * 4
            assert not any(ev["type"] == "done" for ev in capped)

            for marker in ["SLOW_REPLY", "INTERRUPT_ME"]:
                chat = json.loads(request(desk, "/api/desk/chats", {}))
                path = f"/api/desk/chats/{chat['id']}"
                sent = json.loads(request(desk, path + "/send", {"message": marker}))
                assert sent["mode"] == "chat", sent
                start = time.monotonic()
                raw = request(desk, path + "/stream", {"message": marker, "assistant_msg_id": sent["assistant_msg_id"]})
                interrupted = marker == "INTERRUPT_ME"
                text = verify(raw, interrupted)
                if not interrupted:
                    assert time.monotonic() - start > 60, "fixture did not exercise former timeout"
                    assert ": keep-alive" in raw
                state = json.loads(request(desk, "/api/desk/state"))["state"]
                saved = next(c for c in state["chats"] if c["id"] == chat["id"])["messages"][-1]
                assert saved["status"] == ("error" if interrupted else "done"), saved["status"]
                assert saved["text"].startswith(text)
                if not interrupted:
                    assert saved["text"] == text
                memory = json.loads((Path(tmp) / "data/memory" / f"{chat['id']}.json").read_text())
                assert memory["turns"][-1]["content"].startswith(text)
            print("Long response, continuation, >60s stream, Unicode, partial persistence and error regressions passed.")
    finally:
        for proc in processes:
            proc.terminate()
        for proc in processes:
            proc.wait(timeout=10)
        for log in logs:
            log.seek(0)
            print(log.read()[-4000:])
            log.close()
        model.shutdown()


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"::error title=long-response-regression::{exc}", flush=True)
        raise
