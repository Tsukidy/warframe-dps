#!/usr/bin/env node
// Rebuilds research/external/ from manifest.json. See README.md in this directory.
import { createHash } from 'node:crypto';
import { existsSync } from 'node:fs';
import { mkdir, readFile, readdir, rename, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import lzma from 'lzma';
import { parseTarGzip } from 'nanotar';
import { EnvHttpProxyAgent, fetch } from 'undici';
import { cellsHash } from './watch/xlsx.mjs';

const EXIT = { ok: 0, mismatch: 1, usage: 2, conflict: 3, download: 4 };
const SOURCES = ['modules', 'wiki', 'wfcd', 'public-export', 'sheets'];
// These have no versions, so a difference from the manifest is a warning, not an error.
const UNVERSIONED = new Set(['public-export', 'sheets']);

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '../..');
const MANIFEST = path.join(HERE, 'manifest.json');
const WIKI = 'https://wiki.warframe.com';
const EXPORT = 'https://content.warframe.com/PublicExport';
const EXPORT_DIR = 'cache/public-export';
const USER_AGENT = 'reference-cache/1.0';
const HOST_INTERVAL_MS = 550; // at most two requests per second per host
const TRIES = 5;

class Stop extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

let warnings = 0;
function warn(message) {
  warnings += 1;
  console.warn(`warning: ${message}`);
}

const hash = (algorithm, bytes, encoding = 'hex') => createHash(algorithm).update(bytes).digest(encoding);
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const today = () => new Date().toISOString().slice(0, 10);

// ---------------------------------------------------------------- network

const dispatcher = new EnvHttpProxyAgent();
const nextSlot = new Map();

async function download(url) {
  const { host } = new URL(url);
  for (let attempt = 1; ; attempt += 1) {
    const wait = (nextSlot.get(host) ?? 0) - Date.now();
    if (wait > 0) await sleep(wait);
    nextSlot.set(host, Date.now() + HOST_INTERVAL_MS);

    let problem;
    let delay = 2 ** attempt * 1000;
    try {
      const response = await fetch(url, { dispatcher, headers: { 'user-agent': USER_AGENT } });
      if (response.ok) return Buffer.from(await response.arrayBuffer());
      await response.body?.cancel();
      problem = `HTTP ${response.status}`;
      if (response.status !== 429 && response.status < 500) attempt = TRIES;
      const retryAfter = Number(response.headers.get('retry-after'));
      if (retryAfter > 0) delay = Math.min(retryAfter, 60) * 1000;
    } catch (error) {
      const chain = [];
      for (let e = error; e && chain.length < 5; e = e.cause) chain.push(e.message);
      problem = chain.join(': ');
      if (/\b40[37]\b/.test(problem)) attempt = TRIES; // the proxy refuses the host
    }
    if (attempt >= TRIES) throw new Stop(EXIT.download, `${url}: ${problem}`);
    await sleep(delay);
  }
}

async function wikiApi(params) {
  const query = new URLSearchParams({ format: 'json', formatversion: '2', maxlag: '5', ...params });
  for (let attempt = 1; ; attempt += 1) {
    const result = JSON.parse(await download(`${WIKI}/api.php?${query}`));
    if (!result.error) return result.query;
    if (result.error.code !== 'maxlag' || attempt >= TRIES) {
      throw new Stop(EXIT.download, `wiki API: ${result.error.info}`);
    }
    await sleep(5000);
  }
}

// ---------------------------------------------------------------- files

async function readIfThere(file) {
  try {
    return await readFile(file);
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

async function place(file, bytes) {
  await mkdir(path.dirname(file), { recursive: true });
  await writeFile(`${file}.part`, bytes);
  await rename(`${file}.part`, file);
}

const describe = (bytes) => ({ size: bytes.length, sha256: hash('sha256', bytes) });
const matches = (bytes, entry) => bytes.length === entry.size && hash('sha256', bytes) === entry.sha256;

// ---------------------------------------------------------------- check and rebuild

/** Sorts the files of the manifest into good, missing and different. */
async function compare(target, entries) {
  const result = { good: [], missing: [], different: [] };
  for (const entry of entries) {
    const bytes = await readIfThere(path.join(target, entry.path));
    if (!bytes) result.missing.push(entry);
    else result[matches(bytes, entry) ? 'good' : 'different'].push(entry);
  }
  return result;
}

async function check(target, entries) {
  const { good, missing, different } = await compare(target, entries);
  let bad = 0;
  for (const [list, text] of [[missing, 'missing'], [different, 'differs from the manifest']]) {
    for (const entry of list) {
      if (UNVERSIONED.has(entry.source)) {
        warn(`${entry.path}: ${text} (source without versions, recorded ${entry.fetched})`);
      } else {
        console.error(`error: ${entry.path}: ${text}`);
        bad += 1;
      }
    }
  }
  console.log(`${good.length} files match, ${bad} errors, ${warnings} warnings`);
  return bad ? EXIT.mismatch : EXIT.ok;
}

async function rebuild(target, manifest, entries, sources) {
  const pinned = entries.filter((entry) => !UNVERSIONED.has(entry.source));
  const { good, missing, different } = await compare(target, pinned);
  if (different.length) {
    for (const entry of different) console.error(`error: ${entry.path}: exists and differs from the manifest`);
    throw new Stop(EXIT.conflict, 'stopped, nothing was replaced. Delete the file to fetch it again.');
  }
  console.log(`${good.length} pinned files are in place, ${missing.length} to fetch`);

  let done = 0;
  for (const entry of missing.filter((e) => e.source !== 'wfcd')) {
    const bytes = await download(entry.url);
    if (!matches(bytes, entry)) throw new Stop(EXIT.download, `${entry.url}: content differs from the manifest`);
    await place(path.join(target, entry.path), bytes);
    done += 1;
    if (done % 50 === 0) console.log(`  ${done} wiki files fetched`);
  }

  const wfcd = missing.filter((e) => e.source === 'wfcd');
  if (wfcd.length) {
    const members = await wfcdMembers(manifest.wfcd);
    for (const entry of wfcd) {
      const bytes = members.get(entry.path);
      if (!bytes || !matches(bytes, entry)) throw new Stop(EXIT.download, `${entry.path}: differs in the package`);
      await place(path.join(target, entry.path), bytes);
    }
  }

  const recorded = new Map(entries.map((entry) => [entry.path, entry]));
  for (const source of sources.filter((s) => UNVERSIONED.has(s))) {
    for (const file of await fetchUnversioned(source, target, false)) {
      const entry = recorded.get(file.path);
      if (!entry) warn(`${file.path}: not in the manifest`);
      else if (file.sha256 !== entry.sha256) warn(`${file.path}: differs from the copy of ${entry.fetched}`);
    }
  }
  console.log(`done, ${warnings} warnings`);
  return EXIT.ok;
}

// ---------------------------------------------------------------- WFCD

async function wfcdMembers({ tarball, integrity }) {
  const archive = await download(tarball);
  const [algorithm, expected] = integrity.split(/-(.*)/s);
  if (hash(algorithm, archive, 'base64') !== expected) {
    throw new Stop(EXIT.download, `${tarball}: does not match the integrity hash of the package`);
  }
  const members = new Map();
  for (const { name, type, data } of await parseTarGzip(archive)) {
    if (type !== 'file' || !data) continue;
    const inner = name.replace(/^package\//, '');
    if (path.isAbsolute(inner) || inner.split('/').includes('..')) {
      throw new Stop(EXIT.download, `${tarball}: unsafe path ${name}`);
    }
    members.set(`cache/wfcd/${inner}`, Buffer.from(data));
  }
  return members;
}

// ---------------------------------------------------------------- sources without versions

function hashOfCells(bytes, url) {
  try {
    return cellsHash(bytes);
  } catch (error) {
    throw new Stop(EXIT.download, `${url}: ${error.message}`);
  }
}

/** Fetches the files of a source into target; a file that is there is kept unless replace is set. */
async function fetchUnversioned(source, target, replace) {
  const files = [];
  const get = async (relative, url, isValid) => {
    const file = path.join(target, relative);
    let bytes = replace ? null : await readIfThere(file);
    let cells = {};
    if (!bytes) {
      bytes = await download(url);
      if (!isValid(bytes)) throw new Stop(EXIT.download, `${url}: the answer is not the expected kind of file`);
      if (replace && source === 'sheets') cells = { cells: hashOfCells(bytes, url) }; // for watch/watch.mjs
      await place(file, bytes);
    }
    files.push({ source, path: relative, ...describe(bytes), ...cells, url, fetched: today() });
    return bytes;
  };

  if (source === 'sheets') {
    const { sheets } = JSON.parse(await readFile(path.join(HERE, 'sources.json')));
    for (const id of Object.values(sheets)) {
      const url = `https://docs.google.com/spreadsheets/d/${id}/export?format=xlsx`;
      try {
        await get(`cache/sheets/xlsx/${id}.xlsx`, url, (bytes) => bytes.subarray(0, 2).toString() === 'PK');
      } catch (error) {
        if (!(error instanceof Stop)) throw error;
        warn(`sheet ${id} skipped: ${error.message}`);
      }
    }
    return files;
  }

  try {
    const index = await get(`${EXPORT_DIR}/index_en.txt.lzma`, `${EXPORT}/index_en.txt.lzma`, (b) => b[0] === 0x5d);
    for (const line of lzma.decompress(index).split(/\r?\n/).filter(Boolean)) {
      const name = line.split('!')[0];
      if (!/^\w+\.json$/.test(name)) throw new Stop(EXIT.download, `unexpected line in the index: ${line}`);
      await get(`${EXPORT_DIR}/manifests/${name}`, `${EXPORT}/Manifest/${line}`, (b) => b[0] === 0x7b);
    }
  } catch (error) {
    if (!(error instanceof Stop)) throw error;
    warn(`public-export skipped: ${error.message}`);
  }
  return files;
}

// ---------------------------------------------------------------- update

const wikiFileName = (title) =>
  title.replaceAll(' ', '_').replaceAll('/', '__').replaceAll("'", '%27').replaceAll('&', '%26');

/** The page names in the `W:<Page>` citations of the spec. */
async function citedPages() {
  const directory = path.join(REPO, 'docs/mechanics');
  const pages = new Set();
  const placeholders = new Set();
  for (const file of (await readdir(directory)).filter((name) => name.endsWith('.md'))) {
    for (const [, raw] of (await readFile(path.join(directory, file), 'utf8')).matchAll(/`W:([^`\n]+)`/g)) {
      const name = raw.replace(/[#§].*$/, '').trim().replaceAll(' ', '_');
      if (/[<>*{}[\]|]/.test(name)) placeholders.add(name);
      else if (name) pages.add(name);
    }
  }
  return { pages: [...pages].sort(), placeholders: [...placeholders].sort() };
}

async function inBatches(items, ask) {
  const results = [];
  for (let i = 0; i < items.length; i += 50) results.push(await ask(items.slice(i, i + 50).join('|')));
  return results;
}

/** Resolves names to { title, revision } and lists redirects and names without a page. */
async function currentRevisions(names) {
  const found = new Map();
  const redirects = {};
  const missing = [];
  const answers = await inBatches(names, (titles) =>
    wikiApi({ action: 'query', prop: 'revisions', rvprop: 'ids|timestamp|sha1', redirects: '1', titles }));
  const wanted = new Set(names);
  for (const { normalized = [], redirects: redirected = [], pages } of answers) {
    const step = new Map([...normalized, ...redirected].map(({ from, to }) => [from, to]));
    const byTitle = new Map(pages.map((page) => [page.title, page]));
    for (const name of [...wanted]) {
      let title = name;
      const seen = new Set();
      while (step.has(title) && !seen.has(title)) {
        seen.add(title);
        title = step.get(title);
      }
      const page = byTitle.get(title);
      if (!page) continue; // in another batch
      wanted.delete(name);
      if (!page.revisions) missing.push(name);
      else {
        found.set(title, { title, ...page.revisions[0] });
        if (title.replaceAll(' ', '_') !== name) redirects[name] = title.replaceAll(' ', '_');
      }
    }
  }
  missing.push(...wanted);
  return { revisions: [...found.values()], redirects, missing };
}

async function pinWiki(target, source, revisions, older) {
  const entries = [];
  for (const { title, revid, timestamp, sha1 } of revisions) {
    const suffix = older ? `@${revid}` : '';
    const relative = source === 'modules'
      ? `cache/wiki-modules/raw/${title.replace(':', '_').replaceAll('/', '_').replaceAll(' ', '_')}${suffix}.lua`
      : `cache/wiki/${wikiFileName(title)}${suffix}.wiki`;
    const url = `${WIKI}/index.php?oldid=${revid}&action=raw`;
    const file = path.join(target, relative);
    let bytes = await readIfThere(file);
    if (!bytes || hash('sha1', bytes) !== sha1) {
      bytes = await download(url);
      if (hash('sha1', bytes) !== sha1) throw new Stop(EXIT.download, `${url}: does not match the sha1 of the wiki`);
      await place(file, bytes);
    }
    entries.push({ source, path: relative, ...describe(bytes), url, title, revision: revid, timestamp });
    if (entries.length % 50 === 0) console.log(`  ${entries.length} of ${revisions.length} pinned`);
  }
  return entries;
}

async function update(target, manifest, sources) {
  const wanted = JSON.parse(await readFile(path.join(HERE, 'sources.json')));
  const next = { ...manifest };
  const fresh = new Map();

  const older = { modules: [], wiki: [] };
  if (sources.includes('modules') || sources.includes('wiki')) {
    const answers = await inBatches(wanted.olderRevisions, (revids) =>
      wikiApi({ action: 'query', prop: 'revisions', rvprop: 'ids|timestamp|sha1', revids }));
    for (const page of answers.flatMap((answer) => answer.pages ?? [])) {
      const list = page.title.startsWith('Module:') ? older.modules : older.wiki;
      for (const revision of page.revisions) list.push({ title: page.title, ...revision });
    }
    const count = older.modules.length + older.wiki.length;
    if (count !== wanted.olderRevisions.length) {
      throw new Stop(EXIT.download, `the wiki knows only ${count} of the olderRevisions in sources.json`);
    }
  }

  for (const source of sources) {
    console.log(`pinning ${source}`);
    if (source === 'modules') {
      const { revisions, missing } = await currentRevisions(wanted.modules.map((name) => `Module:${name}`));
      if (missing.length) throw new Stop(EXIT.download, `no such module: ${missing.join(', ')}`);
      fresh.set(source, [
        ...(await pinWiki(target, source, revisions, false)),
        ...(await pinWiki(target, source, older.modules, true)),
      ]);
    } else if (source === 'wiki') {
      const { pages, placeholders } = await citedPages();
      const { revisions, redirects, missing } = await currentRevisions(pages);
      next.wiki = { redirects, missing, placeholders };
      fresh.set(source, [
        ...(await pinWiki(target, source, revisions, false)),
        ...(await pinWiki(target, source, older.wiki, true)),
      ]);
      for (const name of missing) warn(`the spec cites \`W:${name}\`, which leads to no page`);
    } else if (source === 'wfcd') {
      const { package: name, version } = wanted.wfcd;
      const { dist } = JSON.parse(await download(`https://registry.npmjs.org/${name.replace('/', '%2f')}/${version}`));
      next.wfcd = { package: name, version, tarball: dist.tarball, integrity: dist.integrity };
      const entries = [];
      for (const [relative, bytes] of await wfcdMembers(next.wfcd)) {
        await place(path.join(target, relative), bytes);
        entries.push({ source, path: relative, ...describe(bytes), url: dist.tarball });
      }
      fresh.set(source, entries);
    } else {
      // A file that could not be fetched keeps its old record.
      const files = await fetchUnversioned(source, target, true);
      const got = new Set(files.map((file) => file.path));
      fresh.set(source, [...files, ...manifest.files.filter((f) => f.source === source && !got.has(f.path))]);
    }
  }

  next.files = SOURCES.flatMap((source) =>
    (fresh.get(source) ?? manifest.files.filter((file) => file.source === source))
      .sort((a, b) => (a.path < b.path ? -1 : 1)));
  await place(MANIFEST, formatManifest(next));
  console.log(`manifest: ${next.files.length} files, ${warnings} warnings`);
  return EXIT.ok;
}

/** One line per file, so that a diff shows which files changed. */
function formatManifest({ files, ...head }) {
  const lines = files.map((file) => `    ${JSON.stringify(file)}`).join(',\n');
  return `${JSON.stringify(head, null, 2).replace(/\n?\}$/, '')}${Object.keys(head).length ? ',' : ''}\n  "files": [\n${lines}\n  ]\n}\n`;
}

// ---------------------------------------------------------------- command line

const USAGE = `usage: node rebuild-external.mjs [--target <dir>] [--only ${SOURCES.join('|')}] [--check | --update]`;

async function main() {
  let options;
  try {
    options = parseArgs({
      options: {
        target: { type: 'string', default: path.join(REPO, 'research/external') },
        only: { type: 'string' },
        check: { type: 'boolean', default: false },
        update: { type: 'boolean', default: false },
      },
    }).values;
  } catch (error) {
    throw new Stop(EXIT.usage, `${error.message}\n${USAGE}`);
  }
  if ((options.check && options.update) || (options.only !== undefined && !SOURCES.includes(options.only))) {
    throw new Stop(EXIT.usage, USAGE);
  }

  const target = path.resolve(options.target);
  const sources = options.only ? [options.only] : SOURCES;
  const manifest = existsSync(MANIFEST) ? JSON.parse(await readFile(MANIFEST)) : { files: [] };
  if (options.update) return update(target, manifest, sources);

  const entries = manifest.files.filter((entry) => sources.includes(entry.source));
  return options.check ? check(target, entries) : rebuild(target, manifest, entries, sources);
}

try {
  process.exitCode = await main();
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`error: ${error.message}`);
  process.exitCode = error.code;
}
await dispatcher.close();
