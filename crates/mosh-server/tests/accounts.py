"""Real Rust brain+desk, disposable Postgres, offline GitHub OAuth provider.
Never exchanges real GitHub credentials. Account mode is explicitly ENABLED.
"""
import http.cookiejar,json,os,socket,subprocess,tempfile,threading,time,urllib.request,urllib.parse,urllib.error,uuid
from pathlib import Path
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import psycopg
ROOT=Path(__file__).resolve().parents[3]
def port():
    with socket.socket() as s:s.bind(('127.0.0.1',0));return s.getsockname()[1]
WHO=8100000000+int(uuid.uuid4().hex[:7],16)
class Github(BaseHTTPRequestHandler):
    def log_message(self,*_):pass
    def do_GET(self):
        q=urllib.parse.parse_qs(urllib.parse.urlparse(self.path).query)
        if self.path.startswith('/login/oauth/authorize'):
            target=q['redirect_uri'][0]+'?'+urllib.parse.urlencode({'state':q['state'][0],'code':str(WHO)})
            self.send_response(302);self.send_header('Location',target);self.end_headers();return
        if self.path=='/user':
            identity=int(self.headers['Authorization'].split()[-1]);value={'id':identity,'login':'account-'+str(identity)}
        else:value={}
        self.send_response(200);self.send_header('Content-Type','application/json');self.end_headers();self.wfile.write(json.dumps(value).encode())
    def do_POST(self):
        body=urllib.parse.parse_qs(self.rfile.read(int(self.headers['Content-Length'])).decode())
        self.send_response(200);self.send_header('Content-Type','application/json');self.end_headers();self.wfile.write(json.dumps({'access_token':body['code'][0]}).encode())
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*_):return None
def request(url,body=None,opener=None,headers=None):
    data=None if body is None else json.dumps(body).encode()
    req=urllib.request.Request(url,data=data,headers={'Content-Type':'application/json',**(headers or {})})
    try:r=(opener or urllib.request.build_opener()).open(req,timeout=30)
    except urllib.error.HTTPError as e:r=e
    raw=r.read().decode()
    try:value=json.loads(raw)
    except json.JSONDecodeError:value=raw
    return r.status,value,{k.lower():v for k,v in r.headers.items()}
def browser():return urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
def main():
    global WHO
    github=ThreadingHTTPServer(('127.0.0.1',0),Github);threading.Thread(target=github.serve_forever,daemon=True).start()
    brain='http://127.0.0.1:'+str(port());desk='http://127.0.0.1:'+str(port())
    processes=[]
    admin=psycopg.connect(os.environ['DATABASE_URL'],autocommit=True)
    ids=[]
    try:
        with tempfile.TemporaryDirectory() as tmp:
            env={**os.environ,'MOSH_AUTH_DISABLED':'0','GITHUB_CLIENT_ID':'offline-test','GITHUB_CLIENT_SECRET':'offline-test-secret','GITHUB_REDIRECT_URI':brain+'/auth/github/callback','MOSH_DESK_CALLBACK_URLS':desk+'/auth/callback','MOSH_AUTH_TEST_PROVIDER':'1','MOSH_AUTH_TEST_GITHUB_URL':'http://127.0.0.1:'+str(github.server_port),'BIND':'127.0.0.1','PORT':brain.rsplit(':',1)[1],'FILES_DIR':tmp+'/files','MOSH_BRAIN_URL':brain,'MOSH_DESK_PUBLIC_URL':desk,'MOSH_DESK_PORT':desk.rsplit(':',1)[1],'MOSH_DESK_DATA_DIR':tmp+'/desk','MOSH_AGENTS_DIR':tmp+'/legacy-agents','MOSH_REGISTRY_DIR':str(ROOT/'registry')}
            for binary in ['target/release/mosh-brain','target/release/mosh-desk']:
                log=open(tmp+'/'+Path(binary).name+'.log','w')
                processes.append(subprocess.Popen([str(ROOT/binary)],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT))
            for base,health in [(brain,'/api/health'),(desk,'/health')]:
                for _ in range(150):
                    try:
                        if request(base+health)[0]==200:break
                    except OSError:pass
                    time.sleep(.1)
                else:raise AssertionError('Account server failed to start: '+''.join(p.read_text() for p in Path(tmp).glob('*.log')))
            for base,path in [(brain,'/api/sessions'),(brain,'/api/files'),(brain,'/api/status'),(desk,'/api/desk/state'),(desk,'/agents'),(brain,'/api/desk/state'),(brain,'/agents')]:assert request(base+path)[0]==401,(base,path)
            assert 'Continue with GitHub' in request(desk+'/')[1]
            assert request(brain+'/auth/github?return_to=https://evil.example/callback')[0]==400
            assert request(brain+'/auth/github/callback?state=bad&code=bad')[0]==400
            assert request(desk+'/auth/callback?state=bad&code=bad')[0]==400
            # Real redirects with independent browser-cookie binding: wrong-browser
            # callback consumes the flow and replay is rejected.
            jar=http.cookiejar.CookieJar();stepped=urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar),NoRedirect())
            location=desk+'/auth/login'
            for _ in range(3):
                status,_,headers=request(location,opener=stepped);assert status==302,(location,status)
                location=headers['location']
            assert location.startswith(brain+'/auth/github/callback?')
            assert request(location)[0]==400,'callback stolen into a different browser must fail'
            assert request(location,opener=stepped)[0]==400,'OAuth state cannot be replayed'
            # Desk handoffs are not bearer tokens; wrong verifier consumes only that handoff.
            location=desk+'/auth/login'
            for _ in range(4):
                status,_,headers=request(location,opener=stepped);assert status==302,(location,status)
                location=headers['location']
            code=urllib.parse.parse_qs(urllib.parse.urlparse(location).query)['code'][0]
            assert request(brain+'/auth/exchange',{'code':code,'verifier':'0'*64})[0]==400
            assert request(brain+'/api/sessions',headers={'Authorization':'Bearer '+code})[0]==401
            assert request(location,opener=stepped)[0]==400,'consumed handoff cannot be used by original browser'
            abandoned=admin.execute('SELECT id FROM mosh_accounts WHERE github_id=%s',(WHO,)).fetchone()
            if abandoned:ids.append(abandoned[0])
            users=[browser(),browser()];accounts=[];remote=[];local=[];skills=[];projects=[]
            for user in users:
                WHO+=1
                status,_,_=request(desk+'/auth/login',opener=user);assert status==200,status
                status,me,_=request(desk+'/auth/me',opener=user);assert status==200,me
                account=me['account'];ids.append(account['id']);accounts.append(account)
                status,state,_=request(desk+'/api/desk/state',opener=user);assert status==200,state
                assert state['state']['user']==account['login']
                # The token is not in the state document at all any more (phase-2.1: it lives in
                # a 0600 file and is never serialised). Asserting `token == ''` was asserting
                # the old leak had been blanked; asserting the key is absent says the browser
                # cannot ask for it in the first place, which is the property we want.
                assert 'token' not in state['state'], sorted(state['state'])
                assert isinstance(state['state'].get('token_set'),bool), 'the page must still learn whether a token exists'
                assert not state['state']['chats']
                status,chat,_=request(desk+'/api/desk/chats',{},user,{'Origin':desk});assert status==200,chat
                local.append(chat['id']);remote.append(chat['session_id'])
                endpoint=desk+'/api/desk/chats/'+chat['id']+'/workspace'
                assert request(endpoint,opener=user)[1]['workspace'] is None
                assert request(endpoint,{'approved':False},user,{'Origin':desk})[0]==403
                assert request(endpoint,{'approved':True,'root':'/tmp/unapproved'},user,{'Origin':desk})[0]==400
                status,project,_=request(endpoint,{'approved':True},user,{'Origin':desk})
                assert status==200 and project['workspace']['id'],project
                projects.append(project['workspace']['id'])
                assert request(endpoint,opener=user)[1]['workspace']['id']==projects[-1]
                assert remote[-1].startswith(account['id']+':'),chat
                status,skill,_=request(desk+'/api/desk/skills',{'name':'private.md','content':'private-account-'+account['id']},user,{'Origin':desk})
                assert status==200,(status,skill)
                skills.append(skill['id'])
                # Test account storage independently of model/tool availability.
                status,state,_=request(desk+'/api/desk/state',opener=user);assert status==200
                assert len(state['state']['chats'])==1
                assert [s['id'] for s in state['skills']]==[skill['id']]
            a,b=users
            assert projects[0]!=projects[1]
            assert request(desk+'/api/desk/chats/'+local[0]+'/workspace',opener=b)[0]==404
            assert request(desk+'/api/desk/chats/'+local[0]+'/workspace',{'approved':True},b,{'Origin':desk})[0]==404
            assert request(desk+'/api/desk/chats/'+local[0]+'/workspace',{'approved':True},a,{'Origin':'https://evil.example'})[0]==403
            state=request(desk+'/api/desk/state',opener=a)[1]
            assert [c['id'] for c in state['state']['chats']]==[local[0]]
            files=request(desk+'/api/desk/all-files',opener=a)[1]['files']
            own=next(f for f in files if f.startswith('skill:'))
            status,contents,_=request(desk+'/api/desk/local-file?'+urllib.parse.urlencode({'key':own}),opener=a)
            assert status==200 and contents['content']=='private-account-'+accounts[0]['id']
            assert request(desk+'/api/desk/local-file?'+urllib.parse.urlencode({'key':own}),opener=b)[0]==404
            assert request(desk+'/api/desk/chats/'+local[0]+'/send',{'message':'cross account'},b,{'Origin':desk})[0]==404
            assert request(desk+'/api/desk/config',{'brain_url':'https://evil.example','token':'steal','user':'spoof'},a,{'Origin':desk})[0]==403
            assert request(desk+'/api/desk/chats',{},a,{'Origin':'https://evil.example'})[0]==403
            # Validate server API isolation with hashed application tokens from DB.
            import hashlib
            tokens=[]
            for account in accounts:
                token=uuid.uuid4().hex+uuid.uuid4().hex;tokens.append(token)
                admin.execute("INSERT INTO mosh_auth_sessions(token_hash,account_id,expires_at) VALUES(%s,%s,now()+interval '1 hour')",(hashlib.sha256(token.encode()).hexdigest(),account['id']))
            for index,token in enumerate(tokens):
                h={'Authorization':'Bearer '+token}
                sessions=request(brain+'/api/sessions',headers=h)[1]['sessions'];assert [s['id'] for s in sessions]==[remote[index]],sessions
                assert request(brain+'/api/sessions/'+remote[1-index]+'/messages',headers=h)[0]==404
                assert request(brain+'/api/chat',{'message':'cross','session_id':remote[1-index]},headers=h)[0]==404
                assert request(brain+'/api/files',headers=h)[1]['files']==[]
            # The online workspace mounts the SAME Rust routes, not just a copy
            # of the HTML. Verify remote session forwarding and private files.
            online_chats=[];online_skills=[]
            for index,token in enumerate(tokens):
                h={'Authorization':'Bearer '+token,'Origin':brain,'X-Mosh-Neon-Intent':'user-granted'}
                status,html,headers=request(brain+'/',headers=h)
                assert status==200 and 'data-workspace-host="brain"' in html
                assert 'latest-message-notice' in html and 'mosh-desk-latest-prompt' in html
                assert 'no-store' in headers['cache-control']
                status,state,_=request(brain+'/api/desk/state',headers=h)
                # Same rule on the hosted brain: the state document carries no token at all.
                assert status==200 and 'token' not in state['state']
                assert state['state']['user']==accounts[index]['login'] and not state['state']['chats']
                status,chat,_=request(brain+'/api/desk/chats',{},headers=h)
                assert status==200 and chat['session_id'].startswith(accounts[index]['id']+':'),chat
                online_chats.append(chat['id'])
                endpoint=brain+'/api/desk/chats/'+chat['id']+'/workspace'
                assert request(endpoint,headers=h)[0]==403
                assert request(endpoint,{'approved':True},headers=h)[0]==403
                status,skill,_=request(brain+'/api/desk/skills',{'name':'online.md','content':'hosted-private-'+accounts[index]['id']},headers=h)
                assert status==200,skill
                online_skills.append(skill['id'])
                # Desktop OS keyring persistence is never exposed by the host.
                status,rejection,_=request(brain+'/api/desk/neon/grant',{'chat_id':chat['id'],'access_granted':True,'purpose':'testing','use_saved':True},headers=h)
                assert status==400 and 'OS keyring' in rejection['error'],rejection
                assert request(brain+'/api/desk/wall/start',{'chat_id':chat['id'],'consent':True},headers=h)[0]==403
                assert request(brain+'/api/desk/config',{'brain_url':'https://evil.example'},headers=h)[0]==403
            for index,token in enumerate(tokens):
                h={'Authorization':'Bearer '+token,'Origin':brain,'X-Mosh-Neon-Intent':'user-granted'}
                state=request(brain+'/api/desk/state',headers=h)[1]
                assert [c['id'] for c in state['state']['chats']]==[online_chats[index]]
                assert [skill['id'] for skill in state['skills']]==[online_skills[index]]
                assert request(brain+'/api/desk/chats/'+online_chats[1-index]+'/send',{'message':'not yours'},headers=h)[0]==404
                files=request(brain+'/api/desk/all-files',headers=h)[1]['files']
                own=next(f for f in files if f.startswith('skill:'))
                assert request(brain+'/api/desk/local-file?'+urllib.parse.urlencode({'key':own}),headers=h)[1]['content']=='hosted-private-'+accounts[index]['id']
                other={'Authorization':'Bearer '+tokens[1-index]}
                assert request(brain+'/api/desk/local-file?'+urllib.parse.urlencode({'key':own}),headers=other)[0]==404
                assert request(brain+'/api/desk/chats',{},headers={'Authorization':'Bearer invalid'})[0]==401
            # Sign-out removes local access and revokes the brain's actual login token.
            assert request(desk+'/auth/logout',{},a,{'Origin':'https://evil.example'})[0]==403
            assert request(desk+'/auth/logout',{},a,{'Origin':desk})[0]==200
            assert request(desk+'/api/desk/state',opener=a)[0]==401
            assert request(desk+'/api/desk/state',opener=b)[0]==200
            WHO=int(accounts[0]['login'].split('-')[-1])
            assert request(desk+'/auth/login',opener=a)[0]==200
            assert request(desk+'/auth/me',opener=a)[1]['account']['id']==accounts[0]['id'],'returning login must not create another account'
            assert request(desk+'/api/desk/state',opener=a)[1]['state']['chats'][0]['id']==local[0]
            direct=browser()
            assert request(brain+'/auth/github',opener=direct)[0]==200
            assert request(brain+'/auth/me',opener=direct)[1]['account']['id']==accounts[0]['id']
            assert request(brain+'/api/desk/state',opener=direct)[1]['state']['chats'][0]['id']==online_chats[0]
            evil_write=request(brain+'/api/desk/chats',{},direct,{'Origin':'https://evil.example'})
            assert evil_write[0] in (403,421), ('cross-origin write must be refused',evil_write)
            evil_logout=request(brain+'/auth/logout',{},direct,{'Origin':'https://evil.example'})
            assert evil_logout[0] in (403,421), ('cross-origin logout must be refused',evil_logout)
            assert request(brain+'/auth/logout',{},direct,{'Origin':brain})[0]==200
            assert request(brain+'/api/sessions',opener=direct)[0]==401
            # Expired/revoked account sessions are not accepted by either API.
            admin.execute("UPDATE mosh_auth_sessions SET expires_at=now()-interval '1 second' WHERE account_id=%s",(accounts[1]['id'],))
            assert request(brain+'/api/sessions',headers={'Authorization':'Bearer '+tokens[1]})[0]==401
            assert request(desk+'/api/desk/state',opener=b)[0]==401
            for p in Path(tmp).rglob('*.json'):
                text=p.read_text();assert 'Bearer ' not in text and 'offline-test-secret' not in text
            for p in Path(tmp).glob('*.log'):
                text=p.read_text();assert '?code=' not in text and '?state=' not in text,'OAuth query logged'
            print('PASS: real GitHub-shaped login/register, account reuse, protected APIs, desk/brain identity, isolated sessions/local data, CSRF, logout and credential isolation.')
    finally:
        for p in processes:p.terminate();p.wait(timeout=10)
        github.shutdown()
        for account in ids:
            admin.execute('DELETE FROM messages WHERE starts_with(session_id,%s)',(account+':',));admin.execute('DELETE FROM sessions WHERE starts_with(id,%s)',(account+':',));admin.execute('DELETE FROM mosh_auth_sessions WHERE account_id=%s',(account,));admin.execute('DELETE FROM mosh_accounts WHERE id=%s',(account,))
        admin.close()
if __name__=='__main__':
    try:main()
    except Exception:
        import traceback
        print('::error title=Account integration::'+traceback.format_exc().replace('%','%25').replace('\n','%0A'),flush=True)
        raise
