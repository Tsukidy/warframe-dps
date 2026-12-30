// Asks each source for its present state and compares it with the manifest. Every function returns
// { changes, problems }: a source that could not be asked is a problem, never "unchanged".
import { createHash } from 'node:crypto';
import { cellsHash } from './xlsx.mjs';

export const WIKI = 'https://wiki.warframe.com';
const EXPORT = 'https://content.warframe.com/PublicExport';
const BATCH = 50;
const MAXLAG_WAIT_MS = 5000;
const VERSIONS = 'Module:Version/data';

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const json = async (get, url) => JSON.parse((await get(url)).bytes);

export async function wikiApi(get, params) {
  const query = new URLSearchParams({ action: 'query', format: 'json', formatversion: '2', maxlag: '5', ...params });
  for (let attempt = 1; ; attempt += 1) {
    const answer = await json(get, `${WIKI}/api.php?${query}`);
    if (!answer.error) return answer.query;
    if (answer.error.code !== 'maxlag' || attempt >= 5) throw new Error(`wiki API: ${answer.error.info}`);
    await sleep(MAXLAG_WAIT_MS);
  }
}

export const rawUrl = (revision) => `${WIKI}/index.php?oldid=${revision}&action=raw`;

/** The pinned pages and modules. The older revisions that findings cite (`…@<revision>.wiki`) are not watched. */
export const watchedPages = (manifest) =>
  manifest.files.filter(({ source, path }) => (source === 'wiki' || source === 'modules') && !/@\d+\.\w+$/.test(path));

export async function checkWiki(get, manifest) {
  const changes = [];
  const problems = [];
  const entries = watchedPages(manifest);
  for (let i = 0; i < entries.length; i += BATCH) {
    const batch = entries.slice(i, i + BATCH);
    let pages;
    try {
      const titles = batch.map((entry) => entry.title).join('|');
      ({ pages } = await wikiApi(get, { prop: 'revisions', rvprop: 'ids|timestamp|comment|size', titles }));
    } catch (error) {
      problems.push({ source: 'wiki', names: batch.map((entry) => entry.title), problem: error.message });
      continue;
    }
    const byTitle = new Map(pages.map((page) => [page.title, page]));
    for (const entry of batch) {
      const page = byTitle.get(entry.title);
      const newest = page?.revisions?.[0];
      if (page?.missing) changes.push({ source: entry.source, name: entry.title, gone: true });
      else if (!newest) problems.push({ source: 'wiki', names: [entry.title], problem: 'no revision in the answer' });
      else if (newest.revid !== entry.revision) changes.push(await describePage(entry, newest));
    }
  }
  return { changes, problems };

  async function describePage(entry, newest) {
    let revisions = [newest];
    try {
      // The newest comment alone can hide an earlier edit that matters, so ask for all of them.
      const { pages } = await wikiApi(get, {
        prop: 'revisions', rvprop: 'ids|timestamp|comment', rvlimit: 'max', rvendid: entry.revision, titles: entry.title,
      });
      revisions = pages[0].revisions;
    } catch (error) {
      problems.push({ source: 'wiki', names: [entry.title], problem: `only the newest edit is known: ${error.message}` });
    }
    return {
      source: entry.source,
      name: entry.title,
      date: newest.timestamp.slice(0, 10),
      from: entry.revision,
      to: newest.revid,
      bytes: newest.size - entry.size,
      edits: revisions.filter((revision) => revision.revid !== entry.revision)
        .map(({ revid, timestamp, comment }) => ({ revision: revid, date: timestamp.slice(0, 10), comment: comment ?? '' })),
      diff: `${WIKI}/index.php?diff=${newest.revid}&oldid=${entry.revision}`,
    };
  }
}

/** The version that 00 §1.1 names, such as "45.0.5.1". */
function baselineOf(overview) {
  const version = overview.match(/targets \*\*Warframe (?:Hotfix|Update) (\d+(?:\.\d+)*)/)?.[1];
  if (!version) throw new Error('docs/mechanics/00-overview.md §1.1 names no target version');
  return version;
}

/** overview: the text of 00-overview.md. The result also holds the baseline, unless the text names none. */
export async function checkVersions(get, overview) {
  let baseline;
  try {
    baseline = baselineOf(overview);
    const { bytes } = await get(`${WIKI}/index.php?title=${VERSIONS}&action=raw`);
    const versions = bytes.toString('utf8').split(/^\s*Name\s*=\s*/m).slice(1).map((block) => ({
      name: block.match(/^"([^"]*)"/)?.[1],
      date: block.match(/^\s*Date\s*=\s*"([^"]*)"/m)?.[1],
      link: block.match(/^\s*ForumLink\s*=\s*"([^"]*)"/m)?.[1],
      time: Number(block.match(/^\s*Timestamp\s*=\s*(\d+)/m)?.[1]),
    }));
    const base = versions.find(({ name }) => name?.split(' ').at(-1) === baseline);
    if (!base?.time) throw new Error(`the list does not hold the baseline ${baseline}`);
    const unreadable = versions.find(({ name, date, time }) => !name || !date || !time);
    if (unreadable) throw new Error(`cannot read the entry ${unreadable.name}`);
    // The entry "TBA" of the list stands for the future and has the date 0000-00-00.
    const changes = versions.filter(({ time, date }) => time > base.time && date !== '0000-00-00')
      .sort((a, b) => a.time - b.time)
      .map(({ name, date, link }) => ({ name, date, link }));
    return { baseline, changes, problems: [] };
  } catch (error) {
    return { baseline, changes: [], problems: [{ source: 'versions', names: [VERSIONS], problem: error.message }] };
  }
}

export async function checkWfcd(get, { package: name, version }) {
  try {
    const { latest } = await json(get, `https://registry.npmjs.org/-/package/${name.replace('/', '%2f')}/dist-tags`);
    if (!latest) throw new Error('the registry names no newest version');
    return { changes: latest === version ? [] : [{ source: 'wfcd', name, from: version, to: latest }], problems: [] };
  } catch (error) {
    return { changes: [], problems: [{ source: 'wfcd', names: [name], problem: error.message }] };
  }
}

/** The lines of the index are "<file>!<hash>", so the index alone shows which files changed. */
export async function checkPublicExport(get, manifest, decompress) {
  const name = 'Public Export';
  try {
    const { bytes, lastModified } = await get(`${EXPORT}/index_en.txt.lzma`);
    const now = new Map((await decompress(bytes)).split(/\r?\n/).filter(Boolean).map((line) => line.split('!')));
    if (!now.size || ![...now].every(([file, hash]) => /^\w+\.json$/.test(file) && hash)) {
      throw new Error('the index does not have the expected form');
    }
    const pinned = new Map(manifest.files
      .filter((entry) => entry.source === 'public-export' && entry.url.includes('/Manifest/'))
      .map((entry) => entry.url.split('/Manifest/')[1].split('!')));
    const files = [...new Set([...pinned.keys(), ...now.keys()])].filter((file) => pinned.get(file) !== now.get(file)).sort();
    if (!files.length) return { changes: [], problems: [] };
    const date = lastModified ? new Date(lastModified).toISOString().slice(0, 10) : undefined;
    return { changes: [{ source: 'public-export', name, date, files }], problems: [] };
  } catch (error) {
    return { changes: [], problems: [{ source: 'public-export', names: [name], problem: error.message }] };
  }
}

/** codes: the names of the sheets in sources.json, { <code>: <id> }. */
export async function checkSheets(get, manifest, codes) {
  const changes = [];
  const problems = [];
  const codeOf = new Map(Object.entries(codes).map(([code, id]) => [id, code]));
  for (const entry of manifest.files.filter(({ source }) => source === 'sheets')) {
    const id = entry.path.match(/([^/]+)\.xlsx$/)[1];
    const name = codeOf.get(id) ?? id;
    try {
      const { bytes } = await get(entry.url);
      const cells = cellsHash(bytes); // also refuses an answer that is no spreadsheet, such as a sign-in page
      const same = entry.cells ? cells === entry.cells : createHash('sha256').update(bytes).digest('hex') === entry.sha256;
      if (!same) changes.push({ source: 'sheets', name, pinned: entry.fetched, proof: entry.cells ? 'cells' : 'file hash' });
    } catch (error) {
      problems.push({ source: 'sheets', names: [name], problem: error.message });
    }
  }
  return { changes, problems };
}
