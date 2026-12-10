// Diagrams in a reply: Mermaid drawn on request, SVG rebuilt from an allow-list.
import assert from 'node:assert/strict';

// A flowchart a reader would actually write, plus one that will not parse.
const MERMAID = `flowchart TD
  A[Ask the question] --> B{Does it need a file?}
  B -->|yes| C[Read it]
  B -->|no| D[Answer]`;
const BROKEN = `flowchart TD
  A[unclosed`;

// An SVG with one harmless shape and three things that must not survive: a script element, an
// event handler, and an external reference.
const HOSTILE_SVG = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40" width="40" height="40" onload="window.__svgRan = true">
  <script>window.__svgRan = true</script>
  <rect x="2" y="2" width="36" height="36" rx="4" fill="#3b82f6" onclick="window.__svgRan = true"/>
  <a href="javascript:alert(1)"><text x="8" y="24" fill="#fff">ok</text></a>
</svg>`;

export async function verifyDiagrams(page, directory) {
  const reply = [
    'Here is how it works:',
    '```mermaid',
    MERMAID,
    '```',
    'And the same thing as a drawing:',
    '```svg',
    HOSTILE_SVG,
    '```',
    '```mermaid',
    BROKEN,
    '```',
  ].join('\n\n');

  await page.evaluate((text) => {
    window.__diagramOriginal = { chats: STATE.chats, activeChatId: STATE.activeChatId };
    STATE.chats = [{ id: 'diagram-regression', title: 'Diagrams', messages: [
      { id: 9101, role: 'user', author: 'You', text: 'Show me a diagram.', ts: Date.now() },
      { id: 9102, role: 'assistant', author: 'Mosh', text, status: 'done', ts: Date.now() },
    ] }];
    STATE.activeChatId = 'diagram-regression';
    switchTab('chat');
    renderActiveChat();
  }, reply);

  // Nothing is drawn until asked, and the source is readable either way: a reader who does not
  // want the library still gets the answer.
  const mermaid = page.locator('[data-diagram="mermaid"]');
  assert.equal(await mermaid.count(), 2, 'both mermaid fences are recognised');
  const drawn = page.locator('[data-diagram="mermaid"] .diagram-canvas svg');
  assert.equal(await drawn.count(), 0, 'nothing mermaid is drawn yet');
  assert.match(await mermaid.first().locator('.diagram-source').textContent(), /Ask the question/);
  assert.equal(await mermaid.first().locator('.diagram-kind').textContent(), 'flowchart diagram');

  // The SVG is drawn immediately, because it is already a drawing — but only after being rebuilt.
  const svgBlock = page.locator('[data-diagram="svg"]');
  assert.equal(await svgBlock.count(), 1);
  assert.equal(await svgBlock.locator('rect').count(), 1, 'the harmless shape survives');
  assert.equal(await svgBlock.locator('script').count(), 0, 'a script inside an svg is dropped');
  assert.equal(await page.locator('[data-diagram="svg"] [onload]').count(), 0, 'handlers are dropped');
  assert.equal(await page.locator('[data-diagram="svg"] [onclick]').count(), 0);
  assert.equal(await page.evaluate(() => window.__svgRan), undefined, 'nothing ran');

  // Draw the first diagram for real, against the vendored library.
  await mermaid.first().locator('[data-draw-diagram]').click();
  await page.waitForFunction(() => {
    const canvas = document.querySelector('[data-diagram="mermaid"] .diagram-canvas svg');
    return Boolean(canvas);
  }, { timeout: 30000 });
  const geometry = await drawn.first().evaluate((el) => ({
    width: el.getBoundingClientRect().width,
    widens: document.documentElement.scrollWidth > window.innerWidth,
  }));
  assert(geometry.width > 40, 'the drawing has a size');
  assert(!geometry.widens, 'a wide diagram scrolls in its block rather than widening the page');
  // An SVG a model wrote keeps its own size: a 40x40 drawing must not become a wall of colour.
  const drawnSvg = await svgBlock.locator('.diagram-static svg').evaluate((el) => el.getBoundingClientRect().width);
  assert(drawnSvg <= 120, `a written SVG keeps its own width, got ${drawnSvg}`);

  // A source with a syntax error says so and keeps the source, rather than showing an empty box.
  await mermaid.nth(1).locator('[data-draw-diagram]').click();
  await mermaid.nth(1).locator('.diagram-problem').waitFor({ timeout: 30000 });
  assert.match(await mermaid.nth(1).locator('.diagram-problem').textContent(), /syntax/);
  assert.match(await mermaid.nth(1).locator('.diagram-source').textContent(), /unclosed/);

  // The drawing opens in the same panel a produced page uses.
  await svgBlock.locator('[data-open-svg]').click();
  await page.waitForFunction(() => {
    const frame = document.getElementById('preview-frame');
    return frame && !frame.hidden && frame.src.startsWith('blob:');
  });
  assert.equal(await page.locator('#preview-panel').isVisible(), true);

  await page.screenshot({ path: `${directory}/diagrams.png` });

  // Put the desk back the way it was found.
  await page.evaluate(() => {
    closePreview();
    STATE.chats = window.__diagramOriginal.chats;
    STATE.activeChatId = window.__diagramOriginal.activeChatId;
    delete window.__diagramOriginal;
    renderActiveChat();
  });
}
