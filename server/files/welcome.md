# Pompei — Leader Brain

Welcome to **Pompei**, the AI Workforce Operating System.

This file is served by the Actix brain server and streamed back to the UI
**word by word**, animated smoothly, with syntax highlighting.

## What you can do

- **Chat** — ask the brain anything. The answer streams back token by token,
  with the current word highlighted.
- **Ask for a file** — type a filename (for example `example.rs` or
  `welcome.md`) and the server returns it, displayed locally, highlighted and
  animated word by word.

## How it works

The server rotates through **five Groq API keys** (`apikey-1` … `apikey-5`),
streams the response from Groq, splits it into words, and sends each word to
the browser over Server-Sent Events. Conversation history is kept in
memory and persisted to **NeonDB**.

One brain. A growing workforce. One system.
