// A polite HTTP client: at most one request per second over all hosts, retries, a generic name.
const USER_AGENT = 'reference-watch/1.0';
const INTERVAL_MS = 1000;
const RETRIES = 3;
const TIMEOUT_MS = 60_000;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Returns { get(url) -> { bytes, lastModified }, close() }; get throws when the source cannot be reached. */
export async function politeClient() {
  const { EnvHttpProxyAgent, fetch } = await import('undici');
  const dispatcher = new EnvHttpProxyAgent();
  let nextSlot = 0;

  async function get(url) {
    for (let attempt = 0; ; attempt += 1) {
      await sleep(nextSlot - Date.now());
      let problem;
      let final = false;
      let delay = 2 ** (attempt + 1) * 1000;
      try {
        const signal = AbortSignal.timeout(TIMEOUT_MS);
        const response = await fetch(url, { dispatcher, signal, headers: { 'user-agent': USER_AGENT } });
        if (response.ok) {
          return { bytes: Buffer.from(await response.arrayBuffer()), lastModified: response.headers.get('last-modified') };
        }
        await response.body?.cancel();
        problem = `HTTP ${response.status}`;
        final = response.status !== 429 && response.status < 500;
        const retryAfter = Number(response.headers.get('retry-after'));
        if (retryAfter > 0) delay = Math.min(retryAfter, 60) * 1000;
      } catch (error) {
        const chain = [];
        for (let e = error; e && chain.length < 5; e = e.cause) chain.push(e.message);
        problem = chain.join(': ');
        final = /\b40[37]\b/.test(problem); // the proxy refuses the host
      } finally {
        nextSlot = Date.now() + INTERVAL_MS;
      }
      if (final || attempt >= RETRIES) throw new Error(problem);
      await sleep(delay);
    }
  }
  return { get, close: () => dispatcher.close() };
}
