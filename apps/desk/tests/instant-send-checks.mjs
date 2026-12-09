// These checks exercise the real Enter handler with the network deliberately
// blocked at creation AND send, shared by the compiled and fixture browser runs.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
export async function verifyInstantSend(page) {
  await page.evaluate(() => {
    window.__instantOriginal={chats:STATE.chats,activeChatId:STATE.activeChatId,skills:STATE.pendingSkills,send:sendMessage};
    // Observe completion of the actual Enter handler, including its final state
    // refresh. STATE.busy intentionally becomes false before that refresh ends.
    sendMessage=(...args)=>{
      const track=!STATE.busy && !!$('chat-input').value.trim();
      const completion=window.__instantOriginal.send(...args);
      if(track)window.__instantDone=completion;
      return completion;
    };
    STATE.activeChatId=null;STATE.pendingSkills=[];switchTab('chat');renderActiveChat();
  });
  let releaseCreate, releaseSend, sent=0;
  const createGate=new Promise((resolve)=>{releaseCreate=resolve;});
  let sendGate=new Promise((resolve)=>{releaseSend=resolve;});
  const chat={id:'instant-regression',title:'Optimistic turn',messages:[],session_id:'test-session'};
  const state=async(route)=>route.fulfill({json:{state:{chats:[chat],user:'Nour',brain_url:'',activity:[],usage:{}},local_agents:[]}});
  const releaseState = await takeRoute(page,'**/api/desk/state',state);
  const create=async(route)=>{await createGate;await route.fulfill({json:chat});};
  const send=async(route)=>{
    sent++;assert.equal(route.request().postDataJSON().message,'Show me immediately');
    await sendGate;
    chat.messages=[{id:99201,role:'user',text:'Show me immediately',ts:Date.now()},{id:99202,role:'assistant',text:'Server result arrived.',status:'done',ts:Date.now()}];
    await route.fulfill({json:{chat,mode:'test'}});
  };
  const releaseCreateRoute = await takeRoute(page,'**/api/desk/chats',create);
  const releaseSendRoute = await takeRoute(page,'**/api/desk/chats/instant-regression/send',send);
  try {
    await page.locator('#chat-input').fill('Show me immediately');
    await page.locator('#chat-input').press('Enter');
    // Neither API is released yet: both the user message and skeleton must exist.
    await page.locator('#messages .msg.user').filter({hasText:'Show me immediately'}).waitFor({timeout:2000});
    assert.equal(await page.locator('#chat-input').inputValue(),'');
    assert.equal(await page.locator('.work-skeleton').count(),1);
    assert.equal(await page.locator('#send-btn').isDisabled(),true);
    assert.equal(sent,0);
    releaseCreate();
    await page.waitForFunction(()=>STATE.activeChatId==='instant-regression');
    assert.equal(await page.locator('#messages .msg.user').count(),1,'creation does not duplicate the optimistic turn');
    // A refresh can arrive after the server persisted the turn but before /send
    // itself returns. The optimistic placeholders must reconcile, not duplicate.
    await page.evaluate(()=>fetchDeskState());
    assert.equal(await page.locator('.work-skeleton').count(),1);
    chat.messages=[{id:99201,role:'user',text:'Show me immediately',ts:Date.now()},{id:99202,role:'assistant',text:'',status:'streaming',ts:Date.now()}];
    await page.evaluate(()=>fetchDeskState());
    assert.equal(await page.locator('#messages .msg.user').count(),1);
    assert.equal(await page.locator('.work-skeleton').count(),1,'persisted assistant replaces the pending skeleton');
    await page.locator('#chat-input').press('Enter');
    releaseSend();
    await page.locator('#messages').filter({hasText:'Server result arrived.'}).waitFor();
    await page.evaluate(()=>window.__instantDone);
    assert.equal(sent,1,'no double Enter request');
    assert.equal(await page.locator('.delivery-state').count(),0);
    assert.equal(await page.locator('.work-skeleton').count(),0);
    chat.messages.unshift({id:99100,role:'assistant',text:'Earlier history.\n\n'.repeat(200),status:'done',ts:Date.now()});
    await page.evaluate(()=>fetchDeskState());
    await page.locator('#messages').evaluate((el)=>{el.scrollTop=0;});
    sendGate=new Promise((resolve)=>{releaseSend=resolve;});
    await page.locator('#chat-input').fill('Show me immediately');
    await page.locator('#chat-input').press('Enter');
    await page.locator('.delivery-state').filter({hasText:'Sending'}).waitFor();
    assert.equal(await page.locator('#messages .msg.user').count(),2,'existing chat also shows the new turn before acknowledgement');
    assert.equal(await page.locator('#messages').evaluate((el)=>el.scrollHeight-el.scrollTop-el.clientHeight<5),true,'explicitly sending a turn reveals it even when previously reading history');
    releaseSend();await page.evaluate(()=>window.__instantDone);
    assert.equal(sent,2);
  } finally {
    releaseCreate();releaseSend();
    await releaseCreateRoute();
    await releaseSendRoute();
    await releaseState();
    await page.evaluate(()=>{
      const saved=window.__instantOriginal;
      STATE.chats=saved.chats;STATE.activeChatId=saved.activeChatId;STATE.pendingSkills=saved.skills;
      pendingTurns.clear();chatWork.delete('instant-regression');renderChatList();renderActiveChat();
    });
  }
  // An unsuccessful creation leaves a visible, recoverable local turn, not a
  // spinner forever or a silent lost composer. Retrying creates the server chat.
  let tries=0;
  const fail=async(route)=>{tries++;await route.fulfill({status:503,json:{error:'Offline creation test'}});};
  const releaseFail = await takeRoute(page,'**/api/desk/chats',fail);
  try {
    await page.evaluate(()=>{STATE.activeChatId=null;renderActiveChat();});
    await page.locator('#chat-input').fill('Recover this message');
    await page.locator('#chat-input').press('Enter');
    await page.evaluate(()=>window.__instantDone);
    await page.locator('#messages').filter({hasText:'Delivery was not confirmed'}).waitFor();
    assert.equal(await page.locator('#chat-input').inputValue(),'Recover this message');
    await page.locator('#chat-input').press('Enter');
    await page.evaluate(()=>window.__instantDone);
    assert.equal(tries,2,'retry of a temporary chat must attempt creation again');
  } finally {
    await releaseFail();
    await page.evaluate(()=>{
      const saved=window.__instantOriginal;
      STATE.chats=saved.chats;STATE.activeChatId=saved.activeChatId;STATE.pendingSkills=saved.skills;
      sendMessage=saved.send;pendingTurns.clear();renderChatList();renderActiveChat();$('chat-input').value='';resizeChatInput();
    });
  }
}
export async function verifyLatestPrompt(page) {
  await page.evaluate(()=>{
    window.__latestOriginal={chats:STATE.chats,activeChatId:STATE.activeChatId,enabled:latestPromptEnabled};
    STATE.chats=[{id:'latest-test',title:'Reader test',messages:[{id:99501,role:'assistant',text:'Long answer\n\n'.repeat(250),ts:Date.now(),status:'done'}]}];
    STATE.activeChatId='latest-test';setLatestPromptEnabled(true);resetLatestPrompt('latest-test');
    switchTab('chat');renderActiveChat();
  });
  const paint=()=>page.evaluate(()=>new Promise((resolve)=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  await paint();
  const append=async()=>{
    await page.evaluate(()=>{const box=$('messages');box.scrollTop=0;updateLatestPrompt();STATE.chats[0].messages[0].text+='\n\nNew content below.';renderActiveChat();});
    await paint();
  };
  try {
    await append();
    await page.locator('#latest-message-notice').waitFor({state:'visible'});
    const before=await page.locator('#messages').evaluate((el)=>el.scrollTop);
    assert.equal(before,0,'new content never drags a reader away from the top');
    await page.locator('#dismiss-latest-prompt').click();
    await append();
    assert.equal(await page.locator('#latest-message-notice').isVisible(),false,'dismissal lasts for this turn');
    await page.evaluate(()=>resetLatestPrompt('latest-test'));
    await append();await append();
    await page.locator('#disable-latest-prompt').click();
    assert.equal(await page.evaluate(()=>localStorage.getItem('mosh-desk-latest-prompt')),'off');
    await append();assert.equal(await page.locator('#latest-message-notice').isVisible(),false);
    await page.evaluate(()=>setLatestPromptEnabled(true));
    await page.locator('#latest-prompt-jump').click();
    assert.equal(await page.locator('#latest-message-notice').isVisible(),false);
    assert.equal(await page.locator('#messages').evaluate((el)=>el.scrollHeight-el.scrollTop-el.clientHeight<5),true);
  } finally {
    await page.evaluate(()=>{
      const saved=window.__latestOriginal;STATE.chats=saved.chats;STATE.activeChatId=saved.activeChatId;setLatestPromptEnabled(saved.enabled);renderChatList();renderActiveChat();
    });
  }
}
export async function verifyPromptPreference(page) {
  const enabled=await page.evaluate(()=>latestPromptEnabled);
  await page.setViewportSize({width:1568,height:882});
  await page.getByRole('button',{name:'Settings',exact:true}).first().click();
  await page.locator('#latest-prompt-setting').uncheck();
  await page.reload();
  await page.waitForFunction(()=>typeof latestPromptEnabled!=='undefined');
  assert.equal(await page.evaluate(()=>latestPromptEnabled),false,'opt-out must survive a reload');
  await page.getByRole('button',{name:'Settings',exact:true}).first().click();
  assert.equal(await page.locator('#latest-prompt-setting').isChecked(),false);
  await page.locator('#latest-prompt-setting').setChecked(enabled);
  await page.locator('.sidebar [data-home]').first().click();
}
