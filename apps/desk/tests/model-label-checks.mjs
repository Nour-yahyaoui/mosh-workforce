// Which model answered, under the answer.
//
// The pool fails over between models silently. Without a label, "the replies got worse" and "a
// smaller model answered" look identical from the outside, and the only way to tell was to read
// server logs. The label is deliberately quiet — it is a fact about the answer, not a badge.
import assert from 'node:assert/strict';

export async function verifyModelLabel(page) {
  await page.setViewportSize({ width: 1568, height: 882 });
  await page.evaluate(() => goHome());
  await page.evaluate(() => {
    const chat = STATE.chats[0];
    chat.messages.push({
      id: 'model-label-probe',
      role: 'assistant',
      author: 'Mosh',
      text: 'A short answer, from a named model.',
      status: 'done',
      ts: Date.now(),
      model: 'openai/gpt-oss-120b',
    });
    STATE.activeChatId = chat.id;
    renderActiveChat();
  });
  await page.waitForSelector('#msg-model-label-probe');

  const label = await page.evaluate(() => {
    const node = document.querySelector('#msg-model-label-probe .msg-model');
    if (!node) return null;
    const style = getComputedStyle(node);
    return {
      text: node.textContent,
      title: node.getAttribute('title'),
      color: style.color,
      fontSize: parseFloat(style.fontSize),
      // It must sit inside the meta line, not float somewhere else in the turn.
      inMeta: !!node.closest('.msg-meta'),
    };
  });

  assert.ok(label, 'a done answer carries the model that produced it');
  assert.match(label.text, /gpt-oss-120b/, 'the label names the model');
  assert.equal(label.title, 'openai/gpt-oss-120b', 'the full id is available on hover');
  assert.ok(label.inMeta, 'the label belongs to the message meta line');
  assert.ok(label.fontSize <= 12, `the label is quiet, got ${label.fontSize}px`);

  // A turn that is still streaming has no model to name yet.
  const streaming = await page.evaluate(() => {
    const chat = STATE.chats[0];
    chat.messages.push({
      id: 'model-label-streaming',
      role: 'assistant',
      author: 'Mosh',
      text: 'still going',
      status: 'streaming',
      ts: Date.now(),
      model: 'openai/gpt-oss-120b',
    });
    renderActiveChat();
    return !!document.querySelector('#msg-model-label-streaming .msg-model');
  });
  assert.equal(streaming, false, 'no label while the answer is still arriving');

  // A person's own message never carries one.
  const userLabel = await page.evaluate(() => {
    const chat = STATE.chats[0];
    const mine = chat.messages.find((m) => m.role === 'user');
    return mine ? !!document.querySelector(`#msg-${mine.id} .msg-model`) : false;
  });
  assert.equal(userLabel, false, 'a user message has no model label');

  await page.evaluate(() => {
    const chat = STATE.chats[0];
    chat.messages = chat.messages.filter((m) => !String(m.id).startsWith('model-label-'));
    renderActiveChat();
  });
}
