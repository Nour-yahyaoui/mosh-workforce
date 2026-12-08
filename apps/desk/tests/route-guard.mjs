// Several features answer the same desk endpoint (state, chats, one send call), so a
// module that loses its claim leaves the next one registering a second handler for a
// URL that already has one. Playwright then chains the request into both handlers:
// the first one's route.fetch() continues to the second, the second fulfils, and the
// first one's fulfil crashes with "Route is already handled!" - naming whichever
// module happened to run later instead of the module that leaked.
//
// Claiming once per URL keeps that honest: a leftover claim is released and reported
// by name, and the release is idempotent because a failed assertion still runs the
// finally block that calls it.
const claims = new WeakMap();

export async function takeRoute(page, pattern, handler) {
  const owned = claims.get(page) || new Map();
  claims.set(page, owned);
  const previous = owned.get(pattern);
  if (previous) {
    throw new Error(`${currentStep} cannot claim ${pattern}: ${previous.owner} still holds it.`);
  }
  owned.set(pattern, { handler, owner: currentStep });
  await page.route(pattern, handler);
  let released = false;
  return async function release() {
    if (released) return;
    released = true;
    if (owned.get(pattern)?.handler === handler) owned.delete(pattern);
    await page.unroute(pattern, handler);
  };
}

// Every feature module names itself while it runs, so a claim left behind is reported
// against the module that made it rather than the one that found it.
let currentStep = 'an unnamed feature';

export async function step(name, run) {
  currentStep = name;
  process.stdout.write(`-- ${name}\n`);
  try {
    return await run();
  } finally {
    currentStep = 'an unnamed feature';
  }
}
