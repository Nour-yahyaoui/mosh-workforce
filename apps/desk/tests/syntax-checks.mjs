// Shared fixture/compiled-Rust coverage for display-only syntax highlighting.
import assert from 'node:assert/strict';
import fs from 'node:fs';
export async function verifySyntaxHighlighting(page) {
  const samples = [
    ['ts', 'interface User { name: string }\nconst count: number = 42; // comment\nconst label = "<script>alert(1)</script> & café";\n'],
    ['tsx', 'export const View = () => <Card title="hello">{"safe"}</Card>;\n'],
    ['rs', '/* outer /* nested */ still comment */\npub fn name<\'a>(value: &\'a str) -> &\'a str {\n  let text = r##"<img src=x onerror=alert(1)>"##;\n  let n: u64 = 42; println!("hello"); value\n}\n'],
  ];
  const aliases = { ts: ['ts', 'typescript', 'TS'], tsx: ['tsx', 'TSX'], rs: ['rs', 'rust', 'Rust'] };
  const checks = await page.evaluate(({ samples, aliases }) => {
    return samples.flatMap(([language, source]) => aliases[language].map((alias) => {
      const node = document.createElement('div');
      node.innerHTML = renderMarkdown('```' + alias + '\n' + source + '```');
      return { alias, text: node.querySelector('code').textContent,
        keywords: node.querySelectorAll('.syntax-keyword').length,
        types: node.querySelectorAll('.syntax-type').length,
        strings: node.querySelectorAll('.syntax-string').length,
        unsafe: node.querySelectorAll('script,img,[onerror]').length };
    }));
  }, { samples, aliases });
  for (const check of checks) {
    const source = samples.find(([language]) => aliases[language].includes(check.alias))[1];
    assert.equal(check.text, source, check.alias + ': exact rendered source');
    assert(check.keywords && check.types && check.strings, check.alias + ': colored syntax');
    assert.equal(check.unsafe, 0, check.alias + ': code never becomes executable HTML');
  }
  const edge = await page.evaluate(() => {
    const text = (source, language) => { const node=document.createElement('div');node.innerHTML=highlightCode(source,language);return node.textContent; };
    const unfinished = "const text: string = 'not finished";
    const raw = 'let text = r###"not closed <script> &';
    const nested = '/* outer /* nested */ still comment */ fn main() {}';
    const node = document.createElement('div');node.innerHTML=highlightCode(nested,'rust');
    const plain = document.createElement('div');plain.innerHTML=renderMarkdown('```unknown\n<script>& raw\n```');
    return { unfinished:text(unfinished,'ts'), raw:text(raw,'rs'),
      crlf:text('fn main() {\r\n}\r\n','rust'),
      comment:node.querySelector('.syntax-comment').textContent,
      plain:plain.querySelector('code').textContent, spans:plain.querySelectorAll('code span').length,
      sql:highlightCode('SELECT 42','sql').includes('syntax-keyword') };
  });
  assert.equal(edge.unfinished, "const text: string = 'not finished");
  assert.equal(edge.raw, 'let text = r###"not closed <script> &');
  // HTML/Markdown normalizes CRLF to LF; highlighting preserves the text.
  assert.equal(edge.crlf, 'fn main() {\n}\n');
  // Rust's block comments nest, so the scan counts depth instead of stopping at the first `*/`.
  assert.equal(edge.comment, '/* outer /* nested */ still comment */');
  assert.equal(edge.plain, '<script>& raw\n');assert.equal(edge.spans, 0);assert.equal(edge.sql, true);
  const saved = await page.evaluate(() => ({ chats: STATE.chats, activeChatId: STATE.activeChatId, theme:themePreference }));
  await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
  try {
    for (const [language, source] of samples) {
      await page.evaluate(({ language, source }) => {
        STATE.chats=[{id:'syntax-test',title:'Syntax',messages:[{id:99701,role:'assistant',text:'```'+language+'\n'+source+'```',status:'done'}]}];
        STATE.activeChatId='syntax-test';switchTab('chat');renderActiveChat();
      }, { language, source });
      for (const theme of ['dark','light']) {
        await page.evaluate((theme) => applyTheme(theme),theme);
        const colors = await page.locator('code .syntax-keyword').first().evaluate((el) => ({ token:getComputedStyle(el).color, body:getComputedStyle(el.closest('code')).color }));
        assert.notEqual(colors.token, colors.body, theme + ': syntax has visible color');
      }
      await page.getByRole('button',{name:'Copy',exact:true}).click();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), source);
      const download = page.waitForEvent('download');
      await page.getByRole('button',{name:'Save as file',exact:true}).click();
      const file = await download;
      assert.equal(file.suggestedFilename(), 'mosh-code.' + language);
      assert.equal(fs.readFileSync(await file.path(),'utf8'), source);
    }
  } finally {
    await page.evaluate((saved) => { STATE.chats=saved.chats;STATE.activeChatId=saved.activeChatId;applyTheme(saved.theme);renderActiveChat(); },saved);
  }
}
