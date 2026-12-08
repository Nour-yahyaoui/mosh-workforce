"""Real Rust desk + real disposable Postgres schema + offline planner/reviewer.
Requires psycopg[binary] and NEON_TEST_ADMIN_URL. Never uses a real Neon account.
"""
import concurrent.futures
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time
import urllib.error
import urllib.request
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import psycopg
from psycopg import sql

ROOT = Path(__file__).resolve().parents[2]
PLAN = {"summary": "Project tracker with project/task relationships.", "assumptions": ["Production access policies and recovery testing still require separate review."], "tables": [
    {"name": "projects", "columns": [{"name": "id", "kind": "uuid", "primary_key": True, "default": "uuid"}, {"name": "name", "kind": "text"}, {"name": "created_at", "kind": "timestamp", "default": "now"}]},
    {"name": "tasks", "columns": [{"name": "id", "kind": "uuid", "primary_key": True, "default": "uuid"}, {"name": "project_id", "kind": "uuid", "reference": {"table": "projects", "column": "id"}}, {"name": "title", "kind": "text"}]},
]}
CALLS = []
MODE = "revise"
EDIT_SCHEMA = ""
class Brain(BaseHTTPRequestHandler):
    def log_message(self, *_): pass
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        status = 200
        if self.path == "/api/sessions": result = {"session_id": str(uuid.uuid4())}
        elif self.path == "/api/orchestrate/plan": result = {"mode": "chat", "goal": "test", "agents": [], "merge_strategy": ""}
        elif self.path == "/api/agents/neon_db":
            CALLS.append(body)
            if body["input"].startswith("PLAN"):
                proposal = {**PLAN, "sql": "DROP SCHEMA public CASCADE;"} if MODE == "malicious" else PLAN
                if MODE == "question": proposal = {"reply":"Should the optional notes be visible to all team members?"}
                if MODE == "edit": proposal = {"summary":"Add optional notes to the existing project table", "tables":[], "changes":[{"operation":"add_column","schema":EDIT_SCHEMA,"table":"projects","column":{"name":"notes","kind":"text","nullable":True}},{"operation":"create_index","schema":EDIT_SCHEMA,"table":"projects","columns":["name"]}]}
                result = {"reply": json.dumps(proposal)}
            else:
                approve = MODE != "reject" and (MODE != "revise" or len([c for c in CALLS if c["input"].startswith("MOSH_REVIEW")]) % 2 == 0)
                result = {"reply": json.dumps({"approved": approve, "good": ["Primary keys and isolated namespace"], "risks": ["Review application access policies"], "changes": [] if approve else ["Verify index coverage"]})}
        else: status, result = 404, {"error": "not mocked"}
        self.send_response(status); self.send_header("Content-Type", "application/json"); self.end_headers()
        self.wfile.write(json.dumps(result).encode())

def request(base, path, body, origin=None, method=None):
    headers = {"Content-Type": "application/json", "X-Mosh-Neon-Intent": "user-granted"}
    if origin: headers["Origin"] = origin
    req = urllib.request.Request(base + path, data=json.dumps(body).encode(), headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=180) as res: return res.status, json.loads(res.read())
    except urllib.error.HTTPError as error:
        raw = error.read().decode()
        try: body = json.loads(raw)
        except json.JSONDecodeError: body = {"error": raw}
        return error.code, body

def main():
    global MODE, EDIT_SCHEMA
    admin = psycopg.connect(os.environ["NEON_TEST_ADMIN_URL"], autocommit=True)
    role = "neon_test_" + uuid.uuid4().hex[:12]
    secret = "private_neon_password_" + uuid.uuid4().hex
    database = admin.info.dbname
    admin.execute(sql.SQL("CREATE ROLE {} LOGIN PASSWORD {}").format(sql.Identifier(role), sql.Literal(secret)))
    admin.execute(sql.SQL("GRANT CREATE ON DATABASE {} TO {}").format(sql.Identifier(database), sql.Identifier(role)))
    dburl = f"postgresql://{role}:{secret}@127.0.0.1:{admin.info.port}/{database}?sslmode=require"
    brain = ThreadingHTTPServer(("127.0.0.1", 0), Brain)
    threading.Thread(target=brain.serve_forever, daemon=True).start()
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0)); port = sock.getsockname()[1]
    base = f"http://127.0.0.1:{port}"
    namespaces = []
    process = None
    try:
        with tempfile.TemporaryDirectory() as tmp:
            env = {**os.environ, "MOSH_DESK_PORT": str(port), "MOSH_BRAIN_URL": f"http://127.0.0.1:{brain.server_port}", "MOSH_DESK_DATA_DIR": tmp + "/data", "MOSH_AGENTS_DIR": tmp + "/agents", "MOSH_REGISTRY_DIR": str(ROOT / "registry"), "MOSH_NEON_ALLOW_LOCAL_TEST_DB": "1"}
            # Test-only OS Secret Service adapter: production still invokes the
            # real secret-tool; this executable never leaves the temporary test dir.
            bindir=Path(tmp)/"bin";bindir.mkdir()
            helper=bindir/"secret-tool"
            helper.write_text("""#!/usr/bin/env python3
import json,os,sys
from pathlib import Path
p=Path(os.environ['MOSH_TEST_KEYRING_FILE'])
if p.with_suffix('.fail').exists(): sys.exit(2)
data=json.loads(p.read_text()) if p.exists() else {}
action=sys.argv[1];chat=sys.argv[-1]
if action=='store':
 data[chat]=sys.stdin.read();p.touch(mode=0o600,exist_ok=True);p.write_text(json.dumps(data))
elif action=='lookup':
 if chat not in data:sys.exit(1)
 print(data[chat])
elif action=='clear':
 data.pop(chat,None);p.write_text(json.dumps(data))
else:sys.exit(2)
""")
            helper.chmod(0o700)
            env.update({"PATH":str(bindir)+os.pathsep+env.get("PATH",""),"MOSH_TEST_KEYRING_FILE":tmp+"/fake-keyring"})
            with open(tmp + "/desk.log", "w") as log:
                process = subprocess.Popen([str(ROOT / "mosh-desk/target/release/mosh-desk")], env=env, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT)
            for _ in range(100):
                try:
                    urllib.request.urlopen(base + "/health", timeout=1).close(); break
                except OSError: time.sleep(.1)
            else: raise AssertionError("desk did not start")
            status, chat = request(base, "/api/desk/chats", {})
            assert status == 200
            request(base, f"/api/desk/chats/{chat['id']}/send", {"message": "Our project tracks projects and tasks for a developer team. Keep this current-chat-memory-marker."})
            grant = {"chat_id": chat["id"], "purpose": "production", "connection_string": dburl, "access_granted": True}
            assert request(base, "/api/desk/neon/grant", {**grant, "access_granted": False})[0] == 403
            assert request(base, "/api/desk/neon/grant", grant, "https://evil.example")[0] == 403
            assert request(base, "/api/desk/neon/grant", {**grant, "purpose": "wrong"})[0] == 400
            assert request(base, "/api/desk/neon/grant", {**grant, "connection_string": "postgres://u:p@evil.example/db"})[0] == 400
            assert not CALLS, "must not ask planner before access consent"
            status, connected = request(base, "/api/desk/neon/grant", grant)
            assert status == 200, connected
            assert connected["run"]["phase"] == "connected"
            assert (Path(tmp) / "agents/neon_db/manifest.json").exists()
            action = {"id": connected["run"]["id"], "capability": connected["capability"]}
            namespace = connected["run"]["namespace"]; namespaces.append(namespace)
            assert not admin.execute("SELECT EXISTS(SELECT 1 FROM pg_namespace WHERE nspname=%s)", (namespace,)).fetchone()[0]
            assert request(base, "/api/desk/neon/execute", action)[0] == 409
            assert request(base, "/api/desk/neon/plan", {**action, "capability": "wrong"})[0] == 404
            status, planned = request(base, "/api/desk/neon/plan", {**action, "requirements": "Use the current project tracker context"})
            assert status == 200 and planned["run"]["phase"] == "ready", planned
            run = planned["run"]
            assert len(run["reviews"]) == 2 and not run["reviews"][0]["approved"] and run["reviews"][1]["approved"]
            assert "current-chat-memory-marker" in json.dumps(CALLS)
            assert secret not in json.dumps(CALLS) and dburl not in json.dumps(CALLS)
            assert not admin.execute("SELECT EXISTS(SELECT 1 FROM pg_namespace WHERE nspname=%s)", (namespace,)).fetchone()[0]
            approval = {**action, "hash": run["hash"], "approval_id":run["approval_id"], "confirmation": "APPLY " + run["hash"][:12], "production_ack": True, "execution_approved": True}
            for invalid in [{"hash": "stale"}, {"production_ack": False}, {"confirmation": "wrong"}, {"execution_approved": False}]:
                assert request(base, "/api/desk/neon/execute", {**approval, **invalid})[0] == 409
            with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
                results = list(executor.map(lambda _: request(base, "/api/desk/neon/execute", approval), range(2)))
            assert sum(status == 200 for status, _ in results) == 1, results
            committed = next(body for status, body in results if status == 200)
            assert committed["run"]["phase"] == "committed", committed
            assert committed["run"]["sql"] == run["sql"]
            tables = admin.execute("SELECT table_name FROM information_schema.tables WHERE table_schema=%s ORDER BY table_name", (namespace,)).fetchall()
            assert tables == [("projects",), ("tasks",)], tables
            assert admin.execute("SELECT count(*) FROM pg_constraint c JOIN pg_namespace n ON n.oid=c.connamespace WHERE n.nspname=%s AND c.contype='f'", (namespace,)).fetchone()[0] == 1
            with urllib.request.urlopen(base + "/api/desk/state") as res: state = json.load(res)
            audit = next(c for c in state["state"]["chats"] if c["id"] == chat["id"])["messages"][-1]["text"]
            assert "Exact SQL executed" in audit and run["sql"] in audit
            assert request(base, "/api/desk/neon/execute", approval)[0] == 409
            # A real existing-table migration, with row values opt-in only.
            EDIT_SCHEMA = namespace
            admin.execute(sql.SQL("INSERT INTO {}.projects (name) VALUES ('keep-existing-row')").format(sql.Identifier(namespace)))
            # Reuse the same capability after COMMIT: no disconnect or reconnect.
            assert action["id"] == committed["run"]["id"]
            assert "keep-existing-row" not in json.dumps(CALLS), "schema inspection must not read row values"
            assert request(base,"/api/desk/neon/inspect",{**action,"sample_table":namespace+".projects"})[0] == 403
            sample_status,sample_result=request(base,"/api/desk/neon/inspect",{**action,"sample_table":namespace+".projects","read_rows_approved":True})
            assert sample_status == 200,sample_result
            MODE="question"
            status, conversation=request(base,"/api/desk/neon/plan",{**action,"requirements":"Can we discuss access first?"})
            assert status == 200 and conversation["run"]["phase"] == "connected" and conversation["run"]["sql"] is None, conversation
            assert "visible to all" in conversation["run"]["summary"]
            MODE="edit"
            status, migration=request(base,"/api/desk/neon/plan",{**action,"requirements":"Add optional notes to the existing projects table"})
            assert status == 200 and migration["run"]["phase"] == "ready", migration
            assert "keep-existing-row" in json.dumps(CALLS), "only consented row samples reach model context"
            draft=migration["run"]
            old_approval={**action,"hash":draft["hash"],"approval_id":draft["approval_id"],"confirmation":"APPLY "+draft["hash"][:12],"execution_approved":True,"production_ack":True}
            # A normal chat revision invalidates the previous exact approval.
            status, turn=request(base,f"/api/desk/chats/{chat['id']}/send",{"message":"Please revise the notes proposal"})
            assert status == 200 and turn["mode"] == "neon" and turn["neon_plan"] == action["id"], turn
            assert request(base,"/api/desk/neon/execute",old_approval)[0] == 409
            status, migration=request(base,"/api/desk/neon/plan",{**action,"requirements":"Confirm optional notes and index on name"})
            draft=migration["run"]
            assert request(base,"/api/desk/neon/execute",old_approval)[0] == 409, "identical SQL must still require a fresh approval revision"
            status, migrated=request(base,"/api/desk/neon/execute",{**action,"hash":draft["hash"],"approval_id":draft["approval_id"],"confirmation":"APPLY "+draft["hash"][:12],"execution_approved":True,"production_ack":True})
            assert status == 200 and migrated["run"]["phase"] == "committed", migrated
            assert admin.execute("SELECT is_nullable FROM information_schema.columns WHERE table_schema=%s AND table_name='projects' AND column_name='notes'",(namespace,)).fetchone() == ("YES",)
            assert admin.execute(sql.SQL("SELECT name,notes FROM {}.projects").format(sql.Identifier(namespace))).fetchall() == [("keep-existing-row",None)]
            # Natural-language entry stays in the transcript and never stores a DSN.
            status, conversation_chat=request(base,"/api/desk/chats",{})
            status, turn=request(base,f"/api/desk/chats/{conversation_chat['id']}/send",{"message":"I want to edit my Neon database"})
            assert status == 200 and turn["mode"] == "neon" and turn["chat"]["messages"][-1]["interaction"]["kind"] == "neon-purpose", turn
            status, turn=request(base,f"/api/desk/chats/{conversation_chat['id']}/send",{"message":"development"})
            assert status == 200 and turn["chat"]["messages"][-1]["interaction"]["kind"] == "neon-connect", turn
            assert request(base,f"/api/desk/chats/{conversation_chat['id']}/send",{"message":dburl})[0] == 400
            for mode in ["malicious", "reject", "revoke", "rollback"]:
                MODE = mode
                status, connected = request(base, "/api/desk/neon/grant", {**grant, "purpose": "testing"})
                assert status == 200, connected
                ns = connected["run"]["namespace"]; namespaces.append(ns)
                action = {"id": connected["run"]["id"], "capability": connected["capability"]}
                if mode == "revoke":
                    assert request(base, "/api/desk/neon/revoke", action)[0] == 200
                    assert request(base, "/api/desk/neon/plan", action)[0] == 404
                    continue
                status, planned = request(base, "/api/desk/neon/plan", action)
                assert status == 200, planned
                if mode in ["malicious", "reject"]:
                    assert planned["run"]["phase"] == "blocked" and planned["run"]["sql"] is None, planned
                    assert request(base, "/api/desk/neon/execute", {**action, "execution_approved": True})[0] == 409
                    assert request(base, "/api/desk/neon/revoke", action)[0] == 200
                else:
                    # A schema created independently after approval must not be
                    # adopted via IF NOT EXISTS or have its tables modified.
                    admin.execute(sql.SQL("CREATE SCHEMA {} AUTHORIZATION {}").format(sql.Identifier(ns), sql.Identifier(role)))
                    run = planned["run"]
                    status, result = request(base, "/api/desk/neon/execute", {**action, "hash": run["hash"], "approval_id":run["approval_id"], "confirmation": "APPLY " + run["hash"][:12], "execution_approved": True})
                    assert status == 409 and "Schema changed" in result["error"], result
                    assert request(base, "/api/desk/neon/revoke", action)[0] == 200
                    assert not admin.execute("SELECT 1 FROM information_schema.tables WHERE table_schema=%s", (ns,)).fetchall()
            status, disposable_chat=request(base,"/api/desk/chats",{})
            status, disposable=request(base,"/api/desk/neon/grant",{**grant,"chat_id":disposable_chat["id"],"purpose":"testing"})
            disposable_action={"id":disposable["run"]["id"],"capability":disposable["capability"]}
            assert request(base,f"/api/desk/chats/{disposable_chat['id']}",{},method="DELETE")[0] == 200
            assert request(base,"/api/desk/neon/plan",disposable_action)[0] == 404, "deleting a chat revokes its DB capability"
            # Saved secrets require explicit consent and never round-trip to the browser.
            status,saved=request(base,"/api/desk/neon/grant",{**grant,"save_connection":True})
            assert status==200,saved
            saved_action={"id":saved["run"]["id"],"capability":saved["capability"]}
            assert secret not in json.dumps(saved)
            assert request(base,"/api/desk/neon/revoke",saved_action)[0]==200
            reuse={"chat_id":chat["id"],"purpose":"testing","use_saved":True,"access_granted":True}
            assert request(base,"/api/desk/neon/grant",{**reuse,"access_granted":False})[0]==403
            status,reconnected=request(base,"/api/desk/neon/grant",reuse)
            assert status==200,reconnected
            assert secret not in json.dumps(reconnected)
            assert request(base,"/api/desk/neon/forget-saved",{"chat_id":chat["id"]},"https://evil.example")[0]==403
            assert request(base,"/api/desk/neon/forget-saved",{"chat_id":chat["id"]})[0]==200
            assert request(base,"/api/desk/neon/grant",reuse)[0]==400
            Path(tmp+"/fake-keyring.fail").touch()
            assert request(base,"/api/desk/neon/grant",{**grant,"save_connection":True})[0]==400,"saving must fail closed when the keyring is unavailable"
            assert request(base,"/api/desk/neon/revoke",{"id":reconnected["run"]["id"],"capability":reconnected["capability"]})[0]==200
            for file in Path(tmp).rglob("*"):
                if file.is_file():
                    content = file.read_bytes()
                    assert secret.encode() not in content and dburl.encode() not in content, "credential persisted or logged"
            print("PASS: Neon consent, real Postgres DDL, Mosh revision loop, memory, strict schema compiler, exact approval/hash, production gate, concurrency/replay, rollback boundary, revocation and secret redaction.")
    finally:
        if process:
            process.terminate(); process.wait(timeout=10)
        brain.shutdown(); brain.server_close()
        for namespace in namespaces:
            admin.execute(sql.SQL("DROP SCHEMA IF EXISTS {} CASCADE").format(sql.Identifier(namespace)))
        admin.execute(sql.SQL("DROP OWNED BY {}").format(sql.Identifier(role)))
        admin.execute(sql.SQL("DROP ROLE {}").format(sql.Identifier(role)))
        admin.close()

if __name__ == "__main__":
    try:
        main()
    except Exception:
        import traceback
        detail = traceback.format_exc().replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        print("::error title=Neon workflow regression::" + detail, flush=True)
        raise
