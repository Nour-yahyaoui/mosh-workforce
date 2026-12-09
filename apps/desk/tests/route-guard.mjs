// Several features answer the same desk endpoint (state, chats, one send call), so two
// modules can end up with a handler on the same URL. Playwright then chains the request
// through both: the first handler's route.fetch() continues into the second, the second
// fulfils, and the first one's fulfil throws "Route is already handled!" - which names
// whichever module happened to run later instead of the module that leaked.
//
// Two rules keep that honest and quiet:
//   * one claim per URL, so a leaked claim is reported against the feature that made it;
//   * a request that is still in flight when a feature ends is drained before the next
//     feature claims routes, and a duplicate fulfil is counted instead of crashing.
// A skipped fulfil is never silent: step() reports the tally at the end of the run.
const claims = new WeakMap();
const inFlight = new WeakMap();
const staleFulfils = [];

export async function takeRoute(page, pattern, handler) {
  const owned = claims.get(page) || new Map();
  claims.set(page, owned);
  const previous = owned.get(pattern);
  if (previous) {
    throw new Error(`${currentStep} cannot claim ${pattern}: ${previous.owner} still holds it.`);
  }
  await settle(page);
  const guarded = async (route) => {
    inFlight.set(page, (inFlight.get(page) || 0) + 1);
    try {
      // A route whose request already left this handler's control must not crash the run;
      // the module that leaked it is reported by step() instead.
      const fulfil = route.fulfill.bind(route);
      route.fulfill = async (options) => {
        try {
          await fulfil(options);
        } catch (error) {
          if (!/already handled/i.test(error.message)) throw error;
          staleFulfils.push({ pattern, owner: currentStep });
        }
      };
      return await handler(route);
    } finally {
      inFlight.set(page, (inFlight.get(page) || 1) - 1);
    }
  };
  owned.set(pattern, { handler: guarded, owner: currentStep });
  await page.route(pattern, guarded);
  let released = false;
  return async function release() {
    if (released) return;
    released = true;
    if (owned.get(pattern)?.handler === guarded) owned.delete(pattern);
    await settle(page);
    await page.unroute(pattern, guarded);
  };
}

// Wait until no handler this suite registered is still running, so a handler that ends
// after its module's finally block cannot answer a request the next module expects. The
// cap keeps a deliberately blocked request (a gate a test never releases) from hanging.
async function settle(page) {
  for (let waited = 0; (inFlight.get(page) || 0) > 0; waited += 50) {
    if (waited >= 5000) {
      console.warn(`-- carrying ${inFlight.get(page)} in-flight request(s) past ${currentStep}`);
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

// Every feature module names itself while it runs, so a claim left behind is reported
// against the module that made it rather than the one that found it.
let currentStep = 'an unnamed feature';

export async function step(name, run) {
  currentStep = name;
  process.stdout.write(`-- ${name}\n`);
  const before = staleFulfils.length;
  try {
    return await run();
  } finally {
    const skipped = staleFulfils.length - before;
    if (skipped) {
      console.warn(`-- ${name}: ignored ${skipped} duplicate response(s) to a request it did not own`);
    }
    currentStep = 'an unnamed feature';
  }
}

// Printed once by the suites so a tolerated leak is visible in CI instead of hidden.
export function reportRouteLeaks() {
  if (!staleFulfils.length) return;
  const owners = [...new Set(staleFulfils.map((entry) => entry.owner))];
  console.warn(`-- ${staleFulfils.length} duplicate response(s) skipped; features involved: ${owners.join(', ')}`);
}
