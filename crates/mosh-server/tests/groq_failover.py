"""Offline model-first/key-second regressions against the real release binary.
No real Groq requests or credentials: python3 crates/mosh-server/tests/groq_failover.py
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

ROOT = Path(__file__).resolve().parents[3]
MODELS = ["openai/gpt-oss-120b", "openai/gpt-oss-20b", "qwen/qwen3.8-27b", "openai/gpt-oss-safeguard-20b"]
KEYS = [f"offline-secret-{i}" for i in range(1, 7)]


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def request(base, path, body=None):
    req = urllib.request.Request(base + path, data=json.dumps(body).encode() if body is not None else None,
                                 headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as response:
        return response.read().decode()


def events(raw):
    return [json.loads(line[6:]) for line in raw.splitlines() if line.startswith("data: ")]


class Model(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        key = self.headers.get("Authorization", "").removeprefix("Bearer ")
        model = body["model"]
        self.server.calls.append((key, model, body["stream"]))
        status, headers, reason = self.server.decide(key, model, body)
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name, value)
        if status != 200:
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            # Deliberately echo a secret and prompt marker. Neither may escape
            # into the brain's API errors/status or logs.
            code = "invalid_api_key" if status == 401 else "model_not_found" if status == 404 else "rate_limit_exceeded"
            self.wfile.write(json.dumps({"error": {"code": code, "message": f"quota limit {key} PRIVATE_PROMPT"}}).encode())
            return
        text = "part one " if reason == "length" else "part two" if self.server.scenario == "continuation" else "ok"
        if body["stream"]:
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for value in [{"choices": [{"delta": {"content": text}}]}, {"choices": [{"delta": {}, "finish_reason": reason}]}]:
                self.wfile.write(("data: " + json.dumps(value) + "\n\n").encode())
            self.wfile.write(b"data: [DONE]\n\n")
        else:
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({"choices": [{"message": {"content": text}, "finish_reason": reason}]}).encode())


def run(scenario):
    model = ThreadingHTTPServer(("127.0.0.1", 0), Model)
    model.calls = []
    model.scenario = scenario

    def decide(key, name, body):
        rate_limited = (429, {"Retry-After": "120"}, "")
        if scenario == "models_before_keys" and key == KEYS[0]:
            return rate_limited
        if scenario == "all_exhausted":
            return rate_limited
        if scenario == "shared_pool" and name == MODELS[0]:
            return rate_limited
        if scenario == "unavailable" and name == MODELS[0]:
            return (404, {}, "")
        if scenario == "invalid_key" and key == KEYS[0]:
            return (401, {}, "")
        if scenario == "bad_request":
            return (400, {}, "")
        if scenario == "recovery" and len(model.calls) == 1:
            return (429, {"Retry-After": "1"}, "")
        if scenario == "continuation":
            if len(model.calls) == 1:
                return (200, {}, "length")
            if name == MODELS[0]:
                return rate_limited
            assert body["messages"][-1]["content"].startswith("Continue exactly"), body
            assert body["messages"][-2]["content"] == "part one ", body
        return (200, {}, "stop")

    model.decide = decide
    threading.Thread(target=model.serve_forever, daemon=True).start()
    port = free_port()
    base = f"http://127.0.0.1:{port}"
    proc = None
    with tempfile.TemporaryDirectory() as tmp:
        log_path = Path(tmp) / "brain.log"
        try:
            env = {**os.environ, "PORT": str(port), "BIND": "127.0.0.1", "DATABASE_URL": "",
                   "FILES_DIR": str(Path(tmp) / "files"), "GROQ_MODEL": MODELS[0], "GROQ_MODELS": "",
                   "GROQ_BASE_URL": f"http://127.0.0.1:{model.server_port}/completions"}
            for i, key in enumerate(KEYS, 1):
                env[f"GROQ_API_KEY_{i}"] = key if scenario != "sixth_only" or i == 6 else ""
            if scenario == "explicit_models":
                env["GROQ_MODELS"] = "test-custom-model"
            with log_path.open("w") as log:
                proc = subprocess.Popen([str(ROOT / "target/release/mosh-brain")], env=env, cwd=ROOT,
                                        stdout=log, stderr=subprocess.STDOUT)
            for _ in range(100):
                if proc.poll() is not None:
                    raise AssertionError(log_path.read_text())
                try:
                    status = json.loads(request(base, "/api/status"))
                    break
                except OSError:
                    time.sleep(.05)
            else:
                raise AssertionError("brain failed to start")
            assert status["keys"] == (1 if scenario == "sixth_only" else 6), status
            assert status["models"] == (["test-custom-model"] if scenario == "explicit_models" else MODELS), status
            result = events(request(base, "/api/chat", {"message": "test"}))
            if scenario in ["all_exhausted", "bad_request"]:
                assert result[-1]["type"] == "error", result
            else:
                assert result[-1]["type"] == "done", result
                # The model that answered travels with the answer: the pool fails over
                # silently, so this is the only honest way to report which one replied.
                assert result[-1].get("model"), result[-1]
                text = "".join(ev["word"] for ev in result if ev["type"] == "word")
                assert text == ("part one part two" if scenario == "continuation" else "ok"), text

            expected = None
            if scenario == "models_before_keys":
                expected = [(KEYS[0], name, True) for name in MODELS] + [(KEYS[1], MODELS[0], True)]
                assert model.calls == expected, model.calls
                events(request(base, "/api/chat", {"message": "another request"}))
                expected += [(KEYS[1], MODELS[0], True)]
            elif scenario == "all_exhausted":
                expected = [(key, name, True) for key in KEYS for name in MODELS]
                assert model.calls == expected, model.calls
                again = events(request(base, "/api/chat", {"message": "another request"}))
                assert again[-1]["type"] == "error", again
                # Same process must skip all cooling routes, without 24 more calls.
            elif scenario == "shared_pool":
                agent = json.loads(request(base, "/api/agents/writer", {"input": "test"}))
                assert agent["reply"] == "ok", agent
                expected = [(KEYS[0], MODELS[0], True), (KEYS[0], MODELS[1], True), (KEYS[0], MODELS[1], False)]
            elif scenario == "sixth_only":
                expected = [(KEYS[5], MODELS[0], True)]
            elif scenario == "unavailable":
                expected = [(KEYS[0], MODELS[0], True), (KEYS[0], MODELS[1], True)]
            elif scenario == "invalid_key":
                expected = [(KEYS[0], MODELS[0], True), (KEYS[1], MODELS[0], True)]
            elif scenario == "bad_request":
                expected = [(KEYS[0], MODELS[0], True)]
            elif scenario == "explicit_models":
                expected = [(KEYS[0], "test-custom-model", True)]
            elif scenario == "recovery":
                time.sleep(1.1)
                events(request(base, "/api/chat", {"message": "try recovered primary"}))
                expected = [(KEYS[0], MODELS[0], True), (KEYS[0], MODELS[1], True), (KEYS[0], MODELS[0], True)]
            elif scenario == "continuation":
                expected = [(KEYS[0], MODELS[0], True), (KEYS[0], MODELS[0], True), (KEYS[0], MODELS[1], True)]
            assert model.calls == expected, (scenario, model.calls, expected)
            exposed = json.dumps(result) + request(base, "/api/status") + log_path.read_text()
            assert not any(key in exposed for key in KEYS), "credential leaked"
            assert "PRIVATE_PROMPT" not in exposed, "provider error body leaked"
            print(f"PASS: {scenario}", flush=True)
        finally:
            if proc is not None:
                proc.terminate()
                proc.wait(timeout=10)
            model.shutdown()
            model.server_close()


if __name__ == "__main__":
    for case in ["models_before_keys", "all_exhausted", "shared_pool", "sixth_only", "unavailable", "invalid_key", "bad_request", "explicit_models", "recovery", "continuation"]:
        run(case)
