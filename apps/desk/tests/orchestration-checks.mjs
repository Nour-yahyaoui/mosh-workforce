// Issue #346: the card and topology render in separate JavaScript scopes.
// Exercise the real state-refresh -> transcript -> card path in both browser suites.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
export async function verifyOrchestrationCards(page) {
  const original = await page.evaluate(() => ({chatId:STATE.activeChatId,tab:STATE.activeTab}));
  const chat = {id:'orchestration-render-regression',title:'Orchestration rendering',messages:[],session_id:'test'};
  const run = {
    id:'orchestration-regression-run',chat_id:chat.id,stage:'proposal',progress:0,
    needs_download_permission:false,missing_agents:[],skills:[],memory_turns_count:0,
    gateway_url:'/agents',logs:[],artifacts:[],agents:[{
      id:'coder',name:'Coder',task:'Render the current run safely',status:'pending',
      installed_now:true,mechanics:[{phase:'plan',label:'Plan'}],active_phase:'plan',output:'',
    }],
  };
  const releaseState = await takeRoute(page,'**/api/desk/state',async(route)=>{
    const response=await route.fetch();const data=await response.json();
    data.state.chats=[chat,...data.state.chats.filter((c)=>c.id!==chat.id)];
    await route.fulfill({json:data});
  });
  try {
    await page.evaluate((id)=>{STATE.activeChatId=id;switchTab('chat');},chat.id);
    for (const stage of ['proposal','downloading','running','merging','ready','cancelled','error']) {
      run.stage=stage;run.progress=stage==='ready'?100:0;
      run.agents[0].status=stage==='ready'?'done':stage==='running'?'running':'pending';
      chat.messages=[{id:99001,role:'assistant',author:'Mosh',status:'done',text:'',ts:Date.now(),run}];
      await page.evaluate(()=>fetchDeskState()); // must reject the test on any render exception
      const badge=page.locator('#orch-orchestration-regression-run .stage-badge');
      assert.equal(await badge.count(),1,`${stage}: card survives a state refresh`);
      assert.equal((await badge.textContent()).startsWith('✓ '),stage==='ready',`${stage}: completion tick only on success`);
      assert.equal(await page.locator('#orch-orchestration-regression-run svg').count()>0,true);
    }
    // Missing-package permission and zero-agent history cards must also render.
    run.stage='proposal';run.needs_download_permission=true;run.missing_agents=['coder'];
    await page.evaluate(()=>fetchDeskState());
    assert.match(await page.locator('.perm-banner').textContent(),/GitHub Download Permission Needed/);
    run.stage='ready';run.agents=[];run.needs_download_permission=false;
    await page.evaluate(()=>fetchDeskState());
    assert.match(await page.locator('#orch-orchestration-regression-run .stage-badge').textContent(),/^✓ /);
  } finally {
    await releaseState();
    await page.evaluate(async(original)=>{
      STATE.activeChatId=original.chatId;
      await fetchDeskState();switchTab(original.tab);
    },original);
  }
}
