// Chat-first Neon UI contract; neon-flow.py separately uses real Postgres.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
import { createRequire } from 'node:module';
const require = createRequire(new URL('../../../.cache/ui-tests/package.json', import.meta.url));
export async function verifyNeonUi(page, directory) {
  // An earlier feature's in-flight state refresh can land here; it is not this module's.
  page.on('pageerror',(error)=>{if(!/already handled/i.test(error.message))throw error;});
  const calls=[];
  let counter=9800, plans=0, run=null;
  const chat={id:'neon-chat-ui-test',title:'Project database',messages:[],session_id:'test'};
  const append=(text,interaction=null,role='assistant') => chat.messages.push({id:++counter,text,interaction,role,author:role==='user'?'YOU':'Mosh · Neon',status:'done',ts:Date.now(),skills:[]});
  const connection='postgresql://fixture:never-persist-this-secret@ep-test.neon.tech/neondb?sslmode=require';
  const releaseState = await takeRoute(page,'**/api/desk/state',async(route)=>{
    const response=await route.fetch(); const data=await response.json(); data.state.chats=[chat,...data.state.chats.filter((c)=>c.id!==chat.id)];
    await route.fulfill({json:data});
  });
  const releaseSend = await takeRoute(page,'**/api/desk/chats/neon-chat-ui-test/send',async(route)=>{
    const body=route.request().postDataJSON();append(body.message,null,'user');
    if(chat.messages.length===1)append('Is this database for testing, development, or a production project?',{kind:'neon-purpose'});
    else if(!run)append('Paste the connection string privately. I will inspect the current schema first.',{kind:'neon-connect',purpose:'production'});
    else { run.phase='connected';run.hash=null; }
    await route.fulfill({json:{mode:'neon',chat,neon_plan:run?.id||null}});
  });
  const releaseNeon = await takeRoute(page,'**/api/desk/neon/*',async(route)=>{
    const body=route.request().postDataJSON(),action=route.request().url().split('/').at(-1);calls.push({action,body});
    if(action==='grant') {
      assert.equal(body.connection_string,connection);assert.equal(body.access_granted,true);assert.equal(body.save_connection,true);assert.equal(body.use_saved,false);
      run={id:'ui-test',chat_id:chat.id,purpose:'production',namespace:'mosh_preview',phase:'connected',host:'ep-test.neon.tech',database:'neondb',hash:null,sql:null};
      append('Connected. pgsql.inspect found an empty database; no rows or schema were changed.',{kind:'neon-session',run_id:run.id,purpose:'production'});
      return route.fulfill({json:{run,capability:'temporary-memory-only-capability'}});
    }
    if(action==='plan') {
      plans++;run={...run,phase:'ready',approval_id:'approval-'+plans,hash:(plans===1?'a':'b').repeat(64),sql:`BEGIN;\nCREATE TABLE "public"."projects" ("id" uuid PRIMARY KEY${plans>1?', "description" text':''});\nCOMMIT;`};
      append(`Here is the ${plans>1?'revised':'initial'} draft. Mosh reviewed integrity and indexes. Production access and recovery still need review.\n\nExact SQL proposed — nothing executed:\n\n\`\`\`sql\n${run.sql}\n\`\`\``,{kind:'neon-approval',run_id:run.id,purpose:'production',hash:run.hash,approval_id:run.approval_id});
      return route.fulfill({json:{run}});
    }
    if(action==='execute') {
      assert.equal(body.approval_id,'approval-2');assert.equal(body.hash,'b'.repeat(64));assert.equal(body.confirmation,'APPLY '+ 'b'.repeat(12));assert.equal(body.execution_approved,true);assert.equal(body.production_ack,true);
      run.phase='committed';append('Completed. Exact SQL executed:\n\n```sql\n'+run.sql+'\n```\nDatabase remains connected.',{kind:'neon-session',run_id:run.id,purpose:'production',outcome:'success'});
      return route.fulfill({json:{run}});
    }
    if(action==='revoke')return route.fulfill({json:{disconnected:true}});
  });
  await page.setViewportSize({width:1568,height:882});
  await page.evaluate((chat)=>{STATE.chats.unshift(chat);STATE.activeChatId=chat.id;switchTab('chat');renderActiveChat();},chat);
  assert.equal(await page.locator('[data-neon-open],.neon-chat-launch,#neon-purpose-stage,#neon-reviews').count(),0,'no wizard or dedicated database launchers');
  await page.locator('#chat-input').fill('Create a Neon database for my project tracker');await page.locator('#send-btn').click();
  await page.locator('[data-neon-action="purpose"][data-purpose="production"]').click();
  await page.locator('[data-neon-action="connect"]').click();
  await page.locator('#neon-connection').fill(connection);
  assert.equal(await page.locator('#messages').textContent().then((t)=>t.includes('never-persist-this-secret')),false);
  await page.locator('#neon-plug').click();
  await page.locator('#neon-error').filter({hasText:'Approve connection'}).waitFor();
  assert.equal(calls.length,0,'no access without explicit consent');
  if(!await page.evaluate(()=>!!window.axe))await page.addScriptTag({path:require.resolve('axe-core/axe.min.js')});
  const audit=async(selector)=>{
    const violations=await page.evaluate(async(selector)=>(await axe.run(document.querySelector(selector),{runOnly:{type:'tag',values:['wcag2a','wcag2aa','wcag21aa']}})).violations.map((v)=>({id:v.id,targets:v.nodes.map((n)=>n.target)})),selector);assert.deepEqual(violations,[]);
  };
  await audit('#neon-dialog');await page.screenshot({path:`${directory}/neon-private-connection.png`});
  await page.locator('.neon-saved-options summary').click();
  await page.locator('#neon-save-connection').check();
  await page.locator('#neon-access-consent').check();await page.locator('#neon-plug').click();
  await page.locator('[data-neon-form="execute"]').waitFor();await page.waitForFunction(()=>!STATE.busy);
  assert.equal(await page.locator('#neon-dialog').isVisible(),false,'modal is only for connection');
  assert.equal(await page.locator('#neon-connection').inputValue(),'');
  assert.equal(calls.filter((c)=>c.action==='execute').length,0);
  await page.locator('#chat-input').fill('Add an optional description field');await page.locator('#send-btn').click();
  await page.locator('#messages').filter({hasText:'revised draft'}).waitFor();await page.waitForFunction(()=>!STATE.busy);
  assert.equal(await page.locator('[data-neon-form="execute"]').count(),1,'only latest draft is approvable');
  assert.equal(plans,2);
  const form=page.locator('[data-neon-form="execute"]');
  assert.equal(await form.locator('button[type="submit"]').isDisabled(),true);
  await page.context().grantPermissions(['clipboard-read','clipboard-write']);
  await form.locator('[data-neon-copy-confirm]').click();
  assert.equal(await page.evaluate(()=>navigator.clipboard.readText()),'APPLY '+ 'b'.repeat(12));
  assert.equal(await form.locator('[name="confirmation"]').inputValue(),'','copy never auto-approves');
  assert.equal(calls.filter((c)=>c.action==='execute').length,0);
  const code=page.locator('#messages .code-block').last();
  // One lexer now colours every language; the class it emits is `syntax-keyword` for all of them,
  // including SQL. The token is the same; only the name is shared.
  assert.ok(await code.locator('.syntax-keyword').count()>0,'SQL keywords are highlighted');
  assert.ok(await code.locator('.syntax-type').count()>0,'SQL types are highlighted');
  const [download]=await Promise.all([page.waitForEvent('download'),code.locator('[data-download-code]').click()]);
  assert.equal(download.suggestedFilename(),'mosh-code.sql');
  const stream=await download.createReadStream();let downloaded='';for await(const chunk of stream)downloaded+=chunk;
  assert.equal(downloaded,run.sql+'\n');
  await code.locator('[data-copy-code]').click();
  assert.equal(await page.evaluate(()=>navigator.clipboard.readText()),run.sql+'\n','syntax colors preserve exact SQL clipboard text');
  const source=`-- SELECT <script>\nSELECT 'it''s <img src=x onerror=alert(1)>', 42, $tag$<b>literal</b>$tag$; /* comment */`;
  const rendered=await page.evaluate((source)=>{
    const el=document.createElement('div');el.innerHTML=highlightSql(source);
    return {text:el.textContent,unsafe:el.querySelectorAll('script,img,b').length,kinds:[...el.children].map((x)=>x.className)};
  },source);
  assert.equal(rendered.text,source);assert.equal(rendered.unsafe,0);
  for(const kind of ['comment','keyword','string','number'])assert.ok(rendered.kinds.includes('sql-'+kind));
  await form.locator('[name="confirmation"]').fill('wrong approval');
  assert.equal(await form.evaluate((f)=>f.checkValidity()),false);
  assert.equal(await form.locator('button[type="submit"]').isDisabled(),true);
  await form.locator('[name="confirmation"]').fill('APPLY '+ 'b'.repeat(12));
  await form.locator('[name="execution"]').check();
  assert.equal(await form.evaluate((f)=>f.checkValidity()),false,'production acknowledgement is required');
  await form.locator('[name="production"]').check();
  assert.equal(await form.evaluate((f)=>f.checkValidity()),true);
  assert.equal(await form.locator('button[type="submit"]').isEnabled(),true);
  for(const theme of ['dark','light']) {
    await page.evaluate((theme)=>document.documentElement.dataset.theme=theme,theme);
    await audit('#messages');
    await page.screenshot({path:`${directory}/neon-sql-${theme}.png`});
  }
  await audit('#messages');await page.screenshot({path:`${directory}/neon-chat-sql-approval.png`});
  assert.equal(await page.evaluate(()=>JSON.stringify(localStorage).includes('temporary-memory-only-capability')||JSON.stringify(localStorage).includes('never-persist-this-secret')),false);
  await page.setViewportSize({width:390,height:844});
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await page.screenshot({path:`${directory}/neon-chat-mobile.png`});
  await form.locator('button[type="submit"]').click();
  await page.locator('#messages').filter({hasText:'Exact SQL executed'}).waitFor();await page.waitForFunction(()=>!STATE.busy);
  assert.equal(calls.filter((c)=>c.action==='execute').length,1);
  assert.match(await page.locator('#stream-status').textContent(),/✓ Step complete/);
  assert.equal(await page.locator('.work-success').filter({hasText:'SQL transaction committed'}).count(),1);
  assert.equal(await page.locator('[data-neon-form="execute"]').count(),0);
  assert.equal(await page.locator('#neon-dialog').isVisible(),false);
  assert.equal(await page.locator('[data-neon-action="disconnect"]').count(),1,'connection survives execution');
  await page.locator('#chat-input').fill('Add another optional field');await page.locator('#send-btn').click();
  await page.waitForFunction(()=>!STATE.busy);
  assert.equal(plans,3,'follow-up edit plans without another connection grant');
  assert.equal(calls.filter((c)=>c.action==='grant').length,1);
  await releaseNeon();await releaseSend();await releaseState();
  await page.evaluate(async()=>{NEON.clear();await fetchDeskState();goHome();});
  await page.setViewportSize({width:1568,height:882});
}
