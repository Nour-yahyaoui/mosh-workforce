// Compiled online brain workspace: real HTTP routes, local disk and brain stream.
// Only the upstream model is mocked. Account-enabled isolation is tested separately
// in crates/mosh-server/tests/accounts.py with real Postgres and the offline OAuth provider.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { verifyInstantSend, verifyLatestPrompt, verifyPromptPreference } from './instant-send-checks.mjs';
const root=process.cwd();
const require=createRequire(path.join(root,'.cache/ui-tests/package.json'));
const {chromium}=require('playwright-core');
const chromiumModule=require('@sparticuz/chromium');
const Chromium=chromiumModule.default||chromiumModule;
if(process.platform==='linux' && chromiumModule.inflate){
  await chromiumModule.inflate(path.resolve(path.dirname(require.resolve('@sparticuz/chromium')),'../bin/al2023.tar.br'));
  process.env.LD_LIBRARY_PATH=['/tmp/al2023/lib',process.env.LD_LIBRARY_PATH].filter(Boolean).join(':');
}
const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'mosh-online-ui-'));
const screenshots=path.join(root,'.cache/ui-live-screenshots');fs.mkdirSync(screenshots,{recursive:true});
let calls=0,log='',browser,child;
const model=http.createServer(async(req,res)=>{
  for await(const _ of req){ /* drain */ }
  calls++;
  res.writeHead(200,{'Content-Type':'text/event-stream'});
  res.end('data: '+JSON.stringify({choices:[{delta:{content:'The hosted Rust workspace replied.'}}]})+'\n\ndata: '+JSON.stringify({choices:[{delta:{},finish_reason:'stop'}]})+'\n\ndata: [DONE]\n\n');
});
await new Promise((resolve)=>model.listen(0,'127.0.0.1',resolve));
const probe=http.createServer();await new Promise((resolve)=>probe.listen(0,'127.0.0.1',resolve));
const port=probe.address().port;await new Promise((resolve)=>probe.close(resolve));
const base=`http://127.0.0.1:${port}`;
const env={...process.env,MOSH_AUTH_DISABLED:'1',PORT:String(port),BIND:'127.0.0.1',DATABASE_URL:'',FILES_DIR:path.join(tmp,'files'),MOSH_WORKSPACE_DATA_DIR:path.join(tmp,'workspace'),MOSH_REGISTRY_DIR:path.join(root,'registry'),GROQ_BASE_URL:`http://127.0.0.1:${model.address().port}/chat`,GROQ_API_KEY_1:'offline-test-only',GROQ_MODELS:'',GROQ_MODEL:'offline-model'};
try {
  child=spawn(path.join(root,'target/release/mosh-brain'),[],{cwd:root,env,stdio:['ignore','pipe','pipe']});
  child.stdout.on('data',(data)=>{log+=data;});child.stderr.on('data',(data)=>{log+=data;});
  let ready=false;
  for(let attempt=0;attempt<150;attempt++){
    if(child.exitCode!==null)throw new Error('Hosted brain exited: '+log);
    try {ready=(await fetch(base+'/api/health')).ok;if(ready)break;}catch{}
    await new Promise((resolve)=>setTimeout(resolve,100));
  }
  assert(ready,'Hosted brain did not start: '+log);
  const response=await fetch(base);assert(response.headers.get('cache-control').includes('no-store'));
  const html=await response.text();assert(html.includes('data-workspace-host="brain"'));assert(html.includes('latest-message-notice'));
  browser=await chromium.launch({executablePath:await Chromium.executablePath(),args:Chromium.args,headless:true});
  const page=await browser.newPage({viewport:{width:1568,height:882},reducedMotion:'reduce'});
  const errors=[];page.on('pageerror',(error)=>errors.push(error.message));
  await page.goto(base);await page.locator('#status-label').filter({hasText:'Online'}).waitFor();
  assert.equal(await page.title(),'Mosh online — Your AI workspace');
  await page.getByRole('button',{name:'Settings',exact:true}).first().click();
  await page.locator('.hosted-workspace-note').filter({hasText:'persistent server disk'}).waitFor();
  assert.equal(await page.locator('.neon-saved-options').isVisible(),false);
  await page.locator('[data-theme-choice="dark"]').click();
  await page.locator('.sidebar [data-home]').first().click();
  await page.locator('#skill-file-input').setInputFiles({name:'online.md',mimeType:'text/markdown',buffer:Buffer.from('Private hosted skill.')});
  await page.locator('#pending-skills').filter({hasText:'online.md'}).waitFor();
  await page.locator('#pending-skills button').click();
  await page.locator('#chat-input').fill('Hello');await page.locator('#chat-input').press('Enter');
  await page.locator('#messages').filter({hasText:'The hosted Rust workspace replied.'}).waitFor();
  await page.waitForFunction(()=>!STATE.busy);
  const state=await(await fetch(base+'/api/desk/state')).json();
  assert.equal(state.state.chats[0].messages.at(-1).text,'The hosted Rust workspace replied.');
  assert.equal(state.skills[0].name,'online.md');assert(calls>0,'real brain calls the mock model');
  const files=await(await fetch(base+'/api/desk/all-files')).json();assert(files.files.some((key)=>key.startsWith('skill:')));
  await verifyInstantSend(page);await verifyLatestPrompt(page);
  await verifyPromptPreference(page);
  await page.reload();assert.equal(await page.locator('html').getAttribute('data-theme'),'dark');
  await page.locator('#status-label').filter({hasText:'Online'}).waitFor();
  await page.screenshot({path:path.join(screenshots,'rust-online-workspace.png')});
  await page.setViewportSize({width:390,height:844});
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  assert.deepEqual(errors,[]);
  console.log('PASS: compiled online brain serves the shared workspace, private storage/skills/files, self-forwarded chat and real model stream, hosted capability labels, instant send/error recovery, prompt controls, themes and mobile layout.');
} catch(error){
  console.error('::error title=Online workspace regression::'+String(error.stack||error).slice(-6000).replaceAll('%','%25').replaceAll('\r','%0D').replaceAll('\n','%0A'));
  console.error(log);throw error;
} finally {
  if(browser)await browser.close();
  if(child && child.exitCode===null){child.kill('SIGTERM');await new Promise((resolve)=>child.once('exit',resolve));}
  await new Promise((resolve)=>model.close(resolve));fs.rmSync(tmp,{recursive:true,force:true});
}
