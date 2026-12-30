#!/usr/bin/env node
// Reports which sources changed since the manifest was written, and which rules and records rest on them. See README.md.
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';
import { collectCitations } from './citations.mjs';
import { sideBySide } from './diff.mjs';
import { politeClient } from './net.mjs';
import { toMarkdown } from './report.mjs';
import {
  baselineOf, checkPublicExport, checkSheets, checkVersions, checkWfcd, checkWiki, rawUrl, watchedPages, wikiApi,
} from './sources.mjs';

export const EXIT = { same: 0, usage: 2, unreachable: 4, changed: 10 };
const USAGE = 'usage: node watch.mjs [--json] [--since <YYYY-MM-DD>] | --diff <Page>';
const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');

class UsageError extends Error {}

/**
 * One run. root: the repository; get and decompress: the network and LZMA, replaced in the tests.
 * Returns { code, output }.
 */
export async function run(args, { root, get, decompress }) {
  let options;
  try {
    options = parseArgs({
      args,
      options: { json: { type: 'boolean', default: false }, since: { type: 'string' }, diff: { type: 'string' } },
    }).values;
  } catch (error) {
    throw new UsageError(`${error.message}\n${USAGE}`);
  }
  const { since } = options;
  if (since !== undefined && (!/^\d{4}-\d\d-\d\d$/.test(since) || Number.isNaN(Date.parse(since)))) throw new UsageError(USAGE);
  if (options.diff !== undefined && (options.json || since)) throw new UsageError(USAGE);

  const readJson = async (name) => JSON.parse(await readFile(path.join(root, 'research/tools', name), 'utf8'));
  const manifest = await readJson('manifest.json');
  const { sheets } = await readJson('sources.json');
  const cited = await collectCitations(root, manifest, Object.keys(sheets));
  if (options.diff !== undefined) return showDiff(options.diff, manifest, cited.resolver, get);

  const baseline = baselineOf(await readFile(path.join(root, 'docs/mechanics/00-overview.md'), 'utf8'));
  const versions = await checkVersions(get, baseline);
  const checks = [
    await checkWiki(get, manifest),
    await checkWfcd(get, manifest.wfcd),
    await checkPublicExport(get, manifest, decompress),
    await checkSheets(get, manifest, sheets),
  ];

  const placesOf = (change) => {
    const targets = {
      wfcd: ['wfcd'],
      'public-export': ['public-export', ...(change.files ?? [])],
      sheets: [`sheet ${change.name}`],
    }[change.source] ?? [change.name];
    const all = new Map(targets.flatMap((target) => cited.places.get(target) ?? []).map((p) => [`${p.file}:${p.line}`, p]));
    return [...all.values()].sort((a, b) => (a.file === b.file ? a.line - b.line : a.file < b.file ? -1 : 1));
  };
  const all = checks.flatMap((check) => check.changes);
  // A change without a date cannot be called old, so it stays.
  const recent = ({ date }) => !since || !date || date >= since;
  const changes = all.filter(recent).map((change) => {
    const places = placesOf(change);
    return { ...change, spec: places.filter((p) => p.section !== null), records: places.filter((p) => p.section === null) };
  }).sort((a, b) => b.spec.length + b.records.length - a.spec.length - a.records.length);

  const pages = watchedPages(manifest);
  const count = (source) => pages.filter((entry) => entry.source === source).length;
  const newVersions = versions.changes.filter(recent);
  const result = {
    date: new Date().toISOString().slice(0, 10),
    since,
    baseline,
    watched: { wiki: count('wiki'), modules: count('modules'), sheets: Object.keys(sheets).length },
    versions: newVersions,
    changes,
    omitted: all.length - changes.length + versions.changes.length - newVersions.length,
    unmatched: [...cited.unmatched].map(([name, places]) => ({ name, places })),
    problems: [...versions.problems, ...checks.flatMap((check) => check.problems)],
  };
  const changed = newVersions.length + changes.length > 0;
  return {
    code: result.problems.length ? EXIT.unreachable : changed ? EXIT.changed : EXIT.same,
    output: options.json ? `${JSON.stringify(result, null, 2)}\n` : toMarkdown(result),
  };
}

async function showDiff(name, manifest, resolver, get) {
  const entries = watchedPages(manifest);
  let wanted;
  if (name.startsWith('Module:')) wanted = name.replaceAll('_', ' ');
  else if (name.startsWith('M:')) {
    const modules = resolver.shortModule(name.slice(2), '', '');
    if (modules.length > 1) throw new UsageError(`${name} stands for several modules, name one: ${modules.join(', ')}`);
    [wanted] = modules;
  } else wanted = resolver.page(name.replace(/^W:/, ''));
  const entry = entries.find(({ title }) => title === wanted);
  if (!entry) throw new UsageError(`${name}: the manifest has no page or module of this name`);
  try {
    const { pages } = await wikiApi(get, { prop: 'revisions', rvprop: 'ids|timestamp', titles: entry.title });
    const newest = pages[0].revisions?.[0];
    if (!newest) return { code: EXIT.changed, output: `${entry.title}: the page no longer exists under this name\n` };
    if (newest.revid === entry.revision) return { code: EXIT.same, output: `${entry.title}: unchanged\n` };
    const texts = [];
    for (const revision of [entry.revision, newest.revid]) texts.push((await get(rawUrl(revision))).bytes.toString('utf8'));
    const head = `${entry.title}: revision ${entry.revision} (${entry.timestamp}) and ${newest.revid} (${newest.timestamp})`;
    return { code: EXIT.changed, output: `${head}\n${await sideBySide(...texts)}\n` };
  } catch (error) {
    return { code: EXIT.unreachable, output: `${entry.title}: could not be checked: ${error.message}\n` };
  }
}

async function main() {
  // A reader such as `head` may close the pipe early.
  process.stdout.on('error', (error) => {
    if (error.code !== 'EPIPE') throw error;
  });
  let client;
  try {
    client = await politeClient();
    const { default: lzma } = await import('lzma');
    const { code, output } = await run(process.argv.slice(2), {
      root: REPO, get: client.get, decompress: (bytes) => lzma.decompress(bytes),
    });
    process.stdout.write(output);
    process.exitCode = code;
  } catch (error) {
    if (error.code === 'ERR_MODULE_NOT_FOUND') console.error('error: run `npm --prefix research/tools ci` first');
    else if (error instanceof UsageError) console.error(`error: ${error.message}`);
    else throw error;
    process.exitCode = EXIT.usage;
  } finally {
    await client?.close();
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) await main();
