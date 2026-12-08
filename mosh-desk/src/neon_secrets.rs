//! Opt-in OS Secret Service storage. Never fall back to plaintext or browser storage.
//! `secret-tool` communicates with the user's unlocked desktop keyring over D-Bus.
use std::{process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, process::Command};

const UNAVAILABLE: &str = "Secure saving needs an unlocked OS Secret Service keyring and secret-tool on this computer. Saving was not confirmed; connect without saving or check the OS keyring before retrying.";

async fn invoke(action: &str, chat_id: &str, secret: Option<&str>) -> Result<Option<String>, String> {
    // IDs are attributes, never a shell command. The password is sent only over stdin.
    let mut command = Command::new("secret-tool");
    command.arg(action);
    if action == "store" { command.arg("--label=Mosh Desk Neon connection"); }
    command.args(["application", "mosh-desk", "chat", chat_id]);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    let work = async {
        let mut child = command.spawn().map_err(|_| UNAVAILABLE.to_owned())?;
        if let Some(value) = secret {
            let mut input = child.stdin.take().ok_or_else(|| UNAVAILABLE.to_owned())?;
            input.write_all(value.as_bytes()).await.map_err(|_| UNAVAILABLE.to_owned())?;
            input.shutdown().await.map_err(|_| UNAVAILABLE.to_owned())?;
        } else { drop(child.stdin.take()); }
        let output = child.wait_with_output().await.map_err(|_| UNAVAILABLE.to_owned())?;
        if !output.status.success() {
            // lookup uses exit 1 for a missing item; no connection is returned.
            if action == "lookup" && output.status.code() == Some(1) { return Ok(None); }
            return Err(UNAVAILABLE.to_owned());
        }
        if action == "lookup" {
            let text = String::from_utf8(output.stdout).map_err(|_| UNAVAILABLE.to_owned())?;
            if text.len() > 4097 { return Err("Saved connection exceeds the permitted size".into()); }
            Ok(Some(text.trim_end_matches('\n').to_owned()))
        } else { Ok(None) }
    };
    tokio::time::timeout(Duration::from_secs(20), work).await.map_err(|_| UNAVAILABLE.to_owned())?
}

pub async fn save(chat: &str, connection: &str) -> Result<(), String> { invoke("store", chat, Some(connection)).await.map(|_| ()) }
pub async fn load(chat: &str) -> Result<String, String> { invoke("lookup", chat, None).await?.ok_or_else(|| "No saved connection for this chat. Paste one privately first.".into()) }
pub async fn forget(chat: &str) -> Result<(), String> { invoke("clear", chat, None).await.map(|_| ()) }
