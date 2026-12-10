// Shared regressions: run against both the design fixture and the compiled Rust app.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { verifySyntaxHighlighting } from './syntax-checks.mjs';
export async function verifyConversation(page, directory) {
  await verifySyntaxHighlighting(page);
  fs.mkdirSync(directory, { recursive: true });
  const code = `const label = "Nour's workspace";\nconsole.log("<main> & safe");\n`;
  const response = [
    '# A readable workspace',
    'Here is **working code**, with `inline code`, emphasis and a [safe link](https://example.com).',
    '---',
    '## Example',
    '```javascript\n' + code + '```',
    '> Keep the conversation in focus.',
    '1. Read the response\n2. Copy the code\n   - Nested detail',
    '| Feature | Status |\n| --- | --- |\n| Markdown | Ready |',
    '<img src=x onerror="window.__unsafeMarkdown = true">',
    '[unsafe](javascript:alert(1))',
    ...Array.from({ length: 24 }, (_, i) => `Paragraph ${i + 1}: More detail stays in the transcript, not behind the composer.`),
  ].join('\n\n');
  await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.evaluate((text) => {
    window.__conversationOriginal = { chats: STATE.chats, activeChatId: STATE.activeChatId };
    STATE.chats = [{ id: 'markdown-regression', title: 'Readable Markdown', messages: [
      { id: 9001, role: 'user', author: 'You', text: 'Show me a clear example.', ts: Date.now() },
      { id: 9002, role: 'assistant', author: 'Mosh', text, status: 'done', ts: Date.now() },
    ] }];
    STATE.activeChatId = 'markdown-regression';
    switchTab('chat');
    renderActiveChat();
  }, response);
  await page.waitForFunction(() => document.querySelector('#messages').scrollTop > 0);
  assert.equal(await page.locator('.md h1').textContent(), 'A readable workspace');
  assert.equal(await page.locator('.md hr').count(), 1);
  assert.equal(await page.locator('.md ol > li').count(), 2);
  assert.equal(await page.locator('.md ol ul li').count(), 1);
  assert.equal(await page.locator('.md table th').count(), 2);
  assert.equal(await page.locator('.md blockquote').count(), 1);
  // The header names the language for a person, not for a highlighter: "JavaScript", not "js".
  assert.equal(await page.locator('.code-block-header .code-lang').textContent(), 'JavaScript');
  assert.equal(await page.locator('.code-block code').textContent(), code);
  assert.equal(await page.locator('.md img, .md script, .md [onerror], .md a[href^="javascript:"]').count(), 0);
  assert.equal(await page.evaluate(() => window.__unsafeMarkdown), undefined);
  const link = page.locator('.md a').first();
  assert.equal(await link.getAttribute('rel'), 'noopener noreferrer');
  // Unfinished/tilde/CRLF fences and indented code are still readable during streaming.
  const partial = await page.evaluate(() => {
    const el = document.createElement('div');
    el.innerHTML = renderMarkdown('~~~rust\r\nfn main() {\r\n  println!("hi");\r\n');
    const unfinished = el.querySelector('.code-block code')?.textContent;
    el.innerHTML = renderMarkdown('    echo hello\n');
    return { unfinished, indented: el.querySelector('.code-block code')?.textContent };
  });
  assert.equal(partial.unfinished, 'fn main() {\n  println!("hi");\n');
  assert.equal(partial.indented, 'echo hello\n');

  // Real browser clipboard, preserving quotes, HTML characters and newlines exactly.
  await page.getByRole('button', { name: 'Copy', exact: true }).click();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), code);
  await page.getByRole('button', { name: 'Copy response', exact: true }).click();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), response);
  await page.getByRole('button', { name: 'Copy message', exact: true }).click();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), 'Show me a clear example.');
  // Explicit denied-permission + legacy fallback and total failure cases.
  const fallback = await page.evaluate(async () => {
    const clipboard = Object.getOwnPropertyDescriptor(navigator, 'clipboard');
    const exec = document.execCommand;
    let selected;
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async () => { throw new Error('denied'); } } });
    document.execCommand = () => { selected = document.querySelector('textarea[aria-label="Copy text"]').value; return true; };
    await writeClipboard('fallback exact text');
    document.execCommand = () => false;
    const button = document.createElement('button');
    await copyChatContent(button, 'cannot copy');
    const label = button.textContent;
    document.execCommand = exec;
    if (clipboard) Object.defineProperty(navigator, 'clipboard', clipboard);
    else delete navigator.clipboard;
    return { selected, label };
  });
  assert.deepEqual(fallback, { selected: 'fallback exact text', label: 'Copy failed' });

  // Streaming follows the bottom only if the reader was already there.
  await page.evaluate(() => {
    document.querySelector('#messages').scrollTop = 0;
    STATE.chats[0].messages[1].text += '\n\nA new streamed sentence.';
    renderActiveChat();
  });
  await page.waitForTimeout(50);
  assert.equal(await page.locator('#messages').evaluate((el) => el.scrollTop), 0);
  await page.evaluate(() => {
    const box = document.querySelector('#messages');
    box.scrollTop = box.scrollHeight;
    STATE.chats[0].messages[1].text += '\n\nAnother streamed sentence.';
    renderActiveChat();
  });
  await page.waitForFunction(() => {
    const box = document.querySelector('#messages');
    return box.scrollHeight - box.clientHeight - box.scrollTop < 2;
  });

  for (const width of [1568, 390, 320]) {
    await page.setViewportSize({ width, height: 882 });
    for (const theme of ['dark', 'light']) {
      await page.evaluate((value) => applyTheme(value), theme);
      const expected = theme === 'light' ? 'rgb(255, 255, 255)' : 'rgb(5, 5, 5)';
      await page.waitForFunction((value) => getComputedStyle(document.body).backgroundColor === value, expected);
      await page.locator('#chat-input').fill('');
      const metrics = await page.evaluate(() => {
        const rect = (s) => document.querySelector(s).getBoundingClientRect();
        const input = rect('#chat-input'), composer = rect('.composer'), messages = rect('#messages');
        const bottom = innerWidth <= 760 ? rect('.bottom-nav').top : innerHeight;
        return { input: input.height, composer: composer.height, transcript: messages.height, adjacent: messages.bottom <= composer.top, visible: composer.bottom <= bottom,
          overflow: document.documentElement.scrollWidth > innerWidth, pageScroll: document.documentElement.scrollHeight > innerHeight };
      });
      assert(metrics.input <= 48, `${width} ${theme}: compact input: ${JSON.stringify(metrics)}`);
      assert(metrics.composer <= 70, `${width} ${theme}: compact composer`);
      assert(metrics.transcript > 882 * .65, `${width} ${theme}: transcript must dominate the viewport: ${JSON.stringify(metrics)}`);
      assert(metrics.adjacent && metrics.visible && !metrics.overflow && !metrics.pageScroll, JSON.stringify(metrics));
      // Long code should scroll inside its block, never widen the page.
      const originalCode = await page.locator('.code-block code').textContent();
      await page.evaluate(() => { document.querySelector('.code-block code').textContent += 'x'.repeat(400); });
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
      await page.locator('.code-block code').evaluate((el, text) => { el.textContent = text; }, originalCode);
      await page.locator('#chat-input').fill('Line one\nLine two\nLine three\nLine four\nLine five\nLine six\nLine seven');
      const expanded = await page.locator('#chat-input').evaluate((el) => el.getBoundingClientRect().height);
      // The field grows with the draft and stops at a ceiling, so a long prompt cannot push the
      // transcript off the screen. The ceiling is the CSS max-height, measured rather than assumed.
      const ceiling = await page.locator('#chat-input').evaluate((el) => parseFloat(getComputedStyle(el).maxHeight));
      assert(expanded > metrics.input && expanded <= ceiling, `${width}: input grows only with draft content`);
      await page.locator('#chat-input').fill('');
      await page.locator('#chat-input').blur();
      await page.evaluate(() => { document.querySelector('#messages').scrollTop = 0; document.querySelector('#desk-notice').hidden = true; });
      await page.screenshot({ path: `${directory}/conversation-${width}-${theme}.png` });
    }
  }
  await page.evaluate(() => {
    STATE.chats = window.__conversationOriginal.chats;
    STATE.activeChatId = window.__conversationOriginal.activeChatId;
    delete window.__conversationOriginal;
    renderActiveChat();
  });
  await page.setViewportSize({ width: 1568, height: 882 });
}
