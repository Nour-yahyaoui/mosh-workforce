// Shared by fixture and compiled Rust browser suites; no OS commands are run.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
export async function verifyProjectFolder(page) {
  const saved=await page.evaluate(()=>({chats:STATE.chats,activeChatId:STATE.activeChatId}));
  const id='project-ui-test';let creates=0,exists=false;
  const handler=async(route)=>{
    if(route.request().method()==='POST'){
      assert.deepEqual(route.request().postDataJSON(),{approved:true});creates++;exists=true;
    }
    await route.fulfill({json:{workspace:exists?{id:'test-project-id',root:'/private/projects/test-project-id'}:null}});
  };
  const releaseWorkspace = await takeRoute(page,'**/api/desk/chats/'+id+'/workspace',handler);
  try {
    await page.evaluate((id)=>{STATE.chats=[{id,title:'Project test',messages:[]}];STATE.activeChatId=id;switchTab('files');},id);
    // The project note lives inside the tree's "Project folder" disclosure, folded by default, so
    // it is opened before it is read — the same click a person makes.
    await page.locator('.workspace-project > summary').click();
    await page.locator('#project-workspace-status').filter({hasText:'No project folder linked'}).waitFor();
    assert.equal(creates,0,'opening Files never creates a project');
    page.once('dialog',(dialog)=>dialog.dismiss());
    await page.locator('#create-project-btn').click();
    assert.equal(creates,0,'rejecting confirmation does nothing');
    page.once('dialog',(dialog)=>dialog.accept());
    await page.locator('#create-project-btn').click();
    await page.locator('#project-workspace-status').filter({hasText:'/private/projects/test-project-id'}).waitFor();
    assert.equal(creates,1);
    assert.equal(await page.locator('#create-project-btn').isDisabled(),true);
    await page.evaluate(()=>{STATE.activeChatId=null;switchTab('files');});
    await page.locator('#project-workspace-status').filter({hasText:'Select an existing chat'}).waitFor();
    assert.equal(await page.locator('#create-project-btn').isDisabled(),true);
  } finally {
    await releaseWorkspace();
    await page.evaluate((saved)=>{STATE.chats=saved.chats;STATE.activeChatId=saved.activeChatId;switchTab('chat');renderActiveChat();},saved);
  }
}
