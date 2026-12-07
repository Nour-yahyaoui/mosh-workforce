"""Real brain + real desk + manual wall worker; no model/network account required."""
import concurrent.futures
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parents[2]

def port():
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        return sock.getsockname()[1]

def call(base, path, body=None, key=None, method=None, origin=None):
    headers = {'Content-Type': 'application/json', 'X-Mosh-Wall-Intent': 'user-granted'}
    if key: headers['Authorization'] = 'Bearer ' + key
    if origin: headers['Origin'] = origin
    req = urllib.request.Request(base + path, data=None if body is None else json.dumps(body).encode(), headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=20) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        raw = error.read().decode()
        try: value = json.loads(raw)
        except json.JSONDecodeError: value = {'error': raw}
        return error.code, value

def wait(base, path):
    for _ in range(150):
        try:
            if call(base, path)[0] == 200: return
        except OSError: pass
        time.sleep(.1)
    raise AssertionError('Test process did not start')

def main():
    processes = []
    key = uuid.uuid4().hex + uuid.uuid4().hex
    brain = f'http://127.0.0.1:{port()}'
    desk = f'http://127.0.0.1:{port()}'
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        env = {k:v for k,v in os.environ.items() if not k.startswith('GROQ_') and k != 'DATABASE_URL'}
        # Even accidental routing cannot reach a real model or production brain.
        env.update({'PORT': brain.rsplit(':',1)[1], 'BIND':'127.0.0.1', 'FILES_DIR':str(tmp/'files'), 'WALL_OWNER_KEY':key, 'GROQ_BASE_URL':'http://127.0.0.1:1/never-call-model', 'MOSH_DESK_PORT':desk.rsplit(':',1)[1], 'MOSH_BRAIN_URL':brain, 'MOSH_WALL_OWNER_KEY':key, 'MOSH_WALL_ALLOW_LOOPBACK':'1', 'MOSH_DESK_DATA_DIR':str(tmp/'data'), 'MOSH_AGENTS_DIR':str(tmp/'agents'), 'MOSH_REGISTRY_DIR':str(ROOT/'registry')})
        try:
            for binary in ['server/target/release/mosh-brain', 'mosh-desk/target/release/mosh-desk']:
                log = open(tmp / (Path(binary).name + '.log'), 'w')
                processes.append(subprocess.Popen([str(ROOT/binary)], cwd=ROOT, env=env, stdout=log, stderr=log))
                log.close()
            wait(brain, '/api/health'); wait(desk, '/health')
            assert call(brain, '/start-wall', {}, method='POST')[0] == 401
            _, chat = call(desk, '/api/desk/chats', {})
            _, other = call(desk, '/api/desk/chats', {})
            assert call(desk, '/api/desk/wall/start', {'chat_id':chat['id'], 'consent':False})[0] == 400
            assert call(desk, '/api/desk/wall/start', {'chat_id':chat['id'], 'consent':True}, origin='https://evil.example')[0] == 400
            # A UI-editable brain URL must never redirect the wall owner secret.
            call(desk, '/api/desk/config', {'brain_url':'https://untrusted.invalid'})
            status, paired = call(desk, '/api/desk/wall/start', {'chat_id':chat['id'], 'consent':True})
            assert status == 200, paired
            sid, worker = paired['session_id'], paired['worker_token']
            config = tmp/'worker.json'; config.write_text(json.dumps({'base_url':brain,'session_id':sid,'worker_token':worker})); config.chmod(0o600)
            prefix = f'/api/wall/{sid}'
            assert call(brain, prefix+'/pending', key=key)[0] == 401, 'owner is not a worker'
            assert call(brain, prefix+'/requests', {'prompt':'bad'}, key=worker)[0] == 401
            assert call(desk, '/api/desk/wall/send', {'chat_id':other['id'],'message':'wrong chat'})[0] == 400
            memdir = tmp/'data/memory'; memdir.mkdir(exist_ok=True)
            for cid, text in [(chat['id'],'only-current-chat-marker postgres://u:dummy-secret@db.neon.tech/db'), (other['id'],'private-other-chat-marker')]:
                (memdir/(cid+'.json')).write_text(json.dumps({'chat_id':cid,'turns':[{'role':'user','author':'User','content':text,'ts':1}],'agent_outputs':[],'skill_ids':[],'artifacts':[]}))
            _, preview = call(desk, '/api/desk/wall/preview', {'chat_id':chat['id']})
            assert 'only-current-chat-marker' in preview['context'] and 'private-other-chat-marker' not in preview['context']
            assert 'dummy-secret' not in preview['context']
            status, sent = call(desk, '/api/desk/wall/send', {'chat_id':chat['id'],'message':'Solve a hard thing'})
            assert status == 200, sent
            rid = sent['request_id']
            assert call(desk, '/api/desk/wall/send', {'chat_id':chat['id'],'message':'double click'})[0] == 400
            command = [sys.executable, str(ROOT/'scripts/wall-client.py'), '--config', str(config), '--allow-loopback-http']
            pending = json.loads(subprocess.check_output(command+['check'], text=True))
            assert pending['request']['id'] == rid and pending['request']['context'] == '', 'memory requires explicit sharing'
            assert call(brain, prefix+'/answers', {'request_id':'wrong','answer':'no'}, key=worker)[0] == 409
            answer = 'A carefully reasoned answer.\n\n```rust\nfn main() {}\n```\nمرحبا'
            with concurrent.futures.ThreadPoolExecutor(max_workers=2) as executor:
                results = list(executor.map(lambda _: call(brain,prefix+'/answers',{'request_id':rid,'answer':answer},key=worker)[0],range(2)))
            assert sorted(results) == [200,409], results
            for _ in range(50):
                _, state = call(desk, '/api/desk/state')
                messages = next(c for c in state['state']['chats'] if c['id']==chat['id'])['messages']
                if messages[-1]['text'] == answer: break
                time.sleep(.2)
            else: raise AssertionError('Exact wall answer not delivered to local chat')
            assert messages[-1]['status'] == 'done'
            assert sum(m['text'] == answer for m in messages) == 1
            _, sent2 = call(desk, '/api/desk/wall/send', {'chat_id':chat['id'],'message':'Second hard task','context':preview['context']})
            assert call(brain,prefix+'/answers',{'request_id':rid,'answer':'replay'},key=worker)[0] == 409
            _, result = call(brain,prefix+'/requests/'+sent2['request_id'],key=key)
            assert result['status'] == 'waiting'
            assert call(desk, '/api/desk/wall/revoke', {})[0] == 200
            assert call(brain,prefix+'/answers',{'request_id':sent2['request_id'],'answer':'late'},key=worker)[0] == 401
            assert call(desk, '/api/desk/wall/send', {'chat_id':chat['id'],'message':'revoked'})[0] == 400
            for file in (tmp/'data').rglob('*'):
                if file.is_file():
                    data = file.read_text()
                    assert key not in data and worker not in data, 'wall credentials persisted in desk data'
            print('PASS: real brain/desk wall pairing, scope isolation, explicit context, CLI fetch, concurrent answer/replay, exact chat delivery, revocation and credential isolation.')
        finally:
            for process in processes: process.terminate()
            for process in processes: process.wait(timeout=10)

if __name__ == '__main__':
    try: main()
    except Exception:
        import traceback
        detail = traceback.format_exc().replace('%','%25').replace('\r','%0D').replace('\n','%0A')
        print('::error title=Manual wall regression::'+detail,flush=True)
        raise
