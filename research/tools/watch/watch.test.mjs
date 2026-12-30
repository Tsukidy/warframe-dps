import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';
import { sideBySide } from './diff.mjs';
import { wikiApi } from './sources.mjs';
import { EXIT, run } from './watch.mjs';
import { cellsHash } from './xlsx.mjs';

const FIXTURES = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fixtures');

/** A zip archive like an export of Google: deflated, with sizes only in the central directory. */
function zip(files) {
  const local = [];
  const central = [];
  let offset = 0;
  for (const [name, text] of Object.entries(files)) {
    const data = deflateRawSync(text);
    const head = Buffer.alloc(30);
    head.writeUInt32LE(0x04034b50, 0);
    head.writeUInt16LE(8, 8);
    head.writeUInt16LE(name.length, 26);
    const entry = Buffer.alloc(46);
    entry.writeUInt32LE(0x02014b50, 0);
    entry.writeUInt16LE(8, 10);
    entry.writeUInt32LE(data.length, 20);
    entry.writeUInt16LE(name.length, 28);
    entry.writeUInt32LE(offset, 42);
    local.push(head, Buffer.from(name), data);
    central.push(entry, Buffer.from(name));
    offset += 30 + name.length + data.length;
  }
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(Object.keys(files).length, 10);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...local, ...central, end]);
}

/** A sheet with the given values in A1, B1, ...; order is the order of the shared strings. */
function sheet(values, order = [...values.keys()]) {
  const cells = values.map((_, i) => `<c r="${'ABC'[i]}1" s="1" t="s"><v>${order.indexOf(i)}</v></c>`).join('');
  return zip({
    'xl/workbook.xml': '<workbook><sheets><sheet name="One" sheetId="1" r:id="r1"/></sheets></workbook>',
    'xl/_rels/workbook.xml.rels': '<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>',
    'xl/sharedStrings.xml': `<sst>${order.map((i) => `<si><t>${values[i]}</t></si>`).join('')}</sst>`,
    'xl/worksheets/sheet1.xml': `<sheetData><row r="1">${cells}<c r="D1" s="2"/><c r="E1"><v>7</v></c></row></sheetData>`,
  });
}

const temporary = [];
after(async () => {
  for (const folder of temporary) await rm(folder, { recursive: true });
});

/** The stored answers say that nothing changed; `change` edits them, `down` lists parts of URLs that cannot be reached. */
async function watch(args, change = () => {}, down = []) {
  const root = await mkdtemp(path.join(os.tmpdir(), 'watch-test-'));
  temporary.push(root);
  await cp(path.join(FIXTURES, 'repo'), root, { recursive: true });
  const manifestFile = path.join(root, 'research/tools/manifest.json');
  const manifest = JSON.parse(await readFile(manifestFile, 'utf8'));
  for (const entry of manifest.files.filter(({ source }) => source === 'sheets')) entry.cells = cellsHash(sheet(['a', 'b']));

  const stored = JSON.parse(readFileSync(path.join(FIXTURES, 'answers.json'), 'utf8'));
  const state = { ...stored, history: {}, texts: {}, sheets: { 'sheet-one': sheet(['a', 'b']), 'sheet-two': sheet(['a', 'b']) }, manifest };
  change(state);
  await writeFile(manifestFile, JSON.stringify(manifest));
  if (state.overview) {
    const file = path.join(root, 'docs/mechanics/00-overview.md');
    await writeFile(file, state.overview(await readFile(file, 'utf8')));
  }

  const get = async (address) => {
    const url = new URL(address);
    if (down.some((part) => address.includes(part))) throw new Error('HTTP 503');
    const answer = (body) => ({ bytes: Buffer.isBuffer(body) ? body : Buffer.from(body), lastModified: 'Fri, 18 Dec 2026 19:43:47 GMT' });
    const query = url.searchParams;
    if (url.pathname === '/api.php') {
      const titles = query.get('titles').split('|');
      const pages = query.has('rvendid')
        ? [{ title: titles[0], revisions: state.history[titles[0]] }]
        : state.pages.filter(({ title }) => titles.includes(title));
      return answer(JSON.stringify({ query: { pages } }));
    }
    if (query.get('title') === 'Module:Version/data') return answer(state.versions.join('\n'));
    if (query.has('oldid')) return answer(state.texts[query.get('oldid')]);
    if (url.host === 'registry.npmjs.org') return answer(JSON.stringify(state.distTags));
    if (url.pathname.endsWith('index_en.txt.lzma')) return answer(state.exportIndex.join('\r\n'));
    if (url.host === 'docs.google.com') return answer(state.sheets[url.pathname.split('/')[3]]);
    throw new Error(`no stored answer for ${address}`);
  };
  return run(args, { root, get, decompress: (bytes) => bytes.toString() });
}

const json = async (...rest) => {
  const { code, output } = await watch(['--json', ...(rest[2] ?? [])], rest[0], rest[1]);
  return { code, ...JSON.parse(output) };
};
const editPage = (state, title, revisions) => {
  state.pages.find((page) => page.title === title).revisions = [revisions[0]];
  state.history[title] = revisions;
};
const alphaChanged = (state) => editPage(state, 'Alpha Page', [
  { revid: 12, timestamp: '2026-12-29T10:00:00Z', comment: 'typo', size: 90 },
  { revid: 11, timestamp: '2026-12-28T10:00:00Z', comment: 'new\nformula `x`', size: 91 },
  { revid: 10, timestamp: '2026-12-20T00:00:00Z', comment: 'pinned', size: 100 },
]);
const where = (places) => places.map(({ file, section, line }) => `${file.split('/').at(-1).slice(0, 2)} ${section} ${line}`);

test('nothing changed: exit 0', async () => {
  const { code, output } = await watch([]);
  assert.equal(code, EXIT.same);
  assert.match(output, /Changed sources: 0/);
});

test('a changed page: all edits, the size, and every spelling of its citations', async () => {
  const { code, changes } = await json(alphaChanged);
  assert.equal(code, EXIT.changed);
  assert.equal(changes.length, 1);
  const [change] = changes;
  assert.equal(change.name, 'Alpha Page');
  assert.equal(change.bytes, -10);
  assert.deepEqual(change.edits.map(({ revision }) => revision), [12, 11]);
  // underscore with a line number, space with §, # in running text, space with a line number in a code block
  assert.deepEqual(where(change.spec), ['00 §1 7', '00 §1.2 11', '00 §1.2 15']);
  assert.deepEqual(change.records.map(({ file, line }) => [file, line]), [['data/curated/weapon_mod/example.toml', 3]]);
});

test('Markdown: versions first, then sources by number of places, comments on one line and escaped', async () => {
  const { output } = await watch([], (state) => {
    editPage(state, 'Beta/Sub', [{ revid: 21, timestamp: '2026-12-29T10:00:00Z', comment: '', size: 101 }]);
    alphaChanged(state);
    state.versions.splice(-1, 0, '\t\tName = "Hotfix 45.0.6",\n\t\tDate = "2027-01-05",\n\t\tForumLink = "https://example.org/6",\n\t\tTimestamp =  300');
  });
  const order = ['Hotfix 45.0.6** (2027-01-05)', '### W:Alpha Page: cited in 4 places', '### W:Beta/Sub: cited in 2 places', '## Could not'];
  const positions = order.map((text) => output.indexOf(text));
  assert.ok(positions.every((position, i) => position > (positions[i - 1] ?? 0)), `${positions}`);
  assert.ok(output.includes('2026-12-28 "new formula \\`x\\`"'));
  assert.ok(output.includes('- spec: `00` §1 (L7), §1.2 (L11, L15)'));
  assert.ok(output.includes('- records: `data/curated/weapon_mod/example.toml`'));
});

test('a page that was deleted or moved is a change', async () => {
  const { code, changes } = await json((state) => {
    Object.assign(state.pages.find(({ title }) => title === 'Gone Page'), { missing: true, revisions: undefined });
  });
  assert.equal(code, EXIT.changed);
  assert.deepEqual(changes.map(({ name, gone }) => [name, gone]), [['Gone Page', true]]);
});

test('modules: short keys, fields, slots and the renderer keys of 07', async () => {
  const cited = async (title) => {
    const { changes } = await json((state) => editPage(state, title, [
      { revid: 99, timestamp: '2026-12-29T10:00:00Z', comment: '', size: 100 },
    ]));
    return where(changes[0].spec);
  };
  assert.deepEqual(await cited('Module:Things/data'), ['00 §1.2 15', '07 §2 5']);
  assert.deepEqual(await cited('Module:Weapons/data/primary'), ['07 §2 5', '07 §3.1 17']);
  assert.deepEqual(await cited('Module:Weapons/data/melee'), ['07 §3.1 17']); // `D:` with a name broken over two lines
  assert.deepEqual(await cited('Module:Stances'), ['07 §2 5']);
  assert.deepEqual(await cited('Module:Stances/data'), ['07 §2 5', '07 §3.1 14']); // the second without backticks
});

test('names that match no entry of the manifest are listed', async () => {
  const { unmatched } = await json();
  assert.deepEqual(unmatched.map(({ name }) => name), ['W:Not_In_Manifest', 'W:Alpha_Page_Two']);
});

test('WFCD and the Public Export', async () => {
  const { code, changes } = await json((state) => {
    state.distTags.latest = '1.0.1';
    state.exportIndex[0] = 'ExportUpgrades_en.json!00_b';
    state.exportIndex.push('ExportNew_en.json!00_a');
  });
  assert.equal(code, EXIT.changed);
  const wfcd = changes.find(({ source }) => source === 'wfcd');
  assert.deepEqual([wfcd.from, wfcd.to, where(wfcd.spec)], ['1.0.0', '1.0.1', ['07 §3 9']]);
  const pe = changes.find(({ source }) => source === 'public-export');
  assert.deepEqual([pe.date, pe.files], ['2026-12-18', ['ExportNew_en.json', 'ExportUpgrades_en.json']]);
  assert.deepEqual(where(pe.spec), ['07 §3 9']);
});

test('spreadsheets: other bytes with the same cells are no change, another cell is', async () => {
  const reordered = sheet(['a', 'b'], [1, 0]);
  assert.notDeepEqual(reordered, sheet(['a', 'b']));
  const { code, changes } = await json((state) => {
    state.sheets['sheet-one'] = sheet(['a', 'c']);
    state.sheets['sheet-two'] = reordered;
  });
  assert.equal(code, EXIT.changed);
  assert.deepEqual(changes.map(({ name, proof }) => [name, proof]), [['PB22', 'cells']]);
  assert.deepEqual(where(changes[0].spec), ['07 §3 9']);
});

test('spreadsheets: without recorded cells a changed file hash is only a hint', async () => {
  const { output } = await watch([], (state) => {
    delete state.manifest.files.find(({ path: file }) => file.includes('sheet-one')).cells;
  });
  assert.match(output, /### sheet PB22[\s\S]*a hint only/);
});

test('a source that cannot be reached is named, and the exit code says so even when others changed', async () => {
  for (const [part, name] of [
    ['prop=revisions', 'Alpha Page'], ['Module:Version', 'Module:Version/data'], ['registry.npmjs.org', '@wfcd/items'],
    ['PublicExport', 'Public Export'], ['sheet-two', 'TEST'],
  ]) {
    const { code, problems } = await json((state) => { state.sheets['sheet-one'] = sheet(['x']); }, [part]);
    assert.equal(code, EXIT.unreachable, part);
    assert.ok(problems.some(({ names }) => names.includes(name)), part);
  }
  const { output } = await watch([], undefined, ['registry.npmjs.org']);
  assert.match(output, /Could not be checked: 1\n\n- wfcd: @wfcd\/items: HTTP 503/);
});

test('an answer that is no spreadsheet, and a baseline that the version list lacks, count as unreachable', async () => {
  const { code, problems } = await json((state) => {
    state.sheets['sheet-one'] = Buffer.from('<html>sign in</html>');
    state.versions = state.versions.filter((block) => !block.includes('45.0.5.1'));
  });
  assert.equal(code, EXIT.unreachable);
  assert.deepEqual(problems.map(({ source }) => source), ['versions', 'sheets']);
});

test('a spec that names no baseline is a problem of the versions; the other sources are still checked', async () => {
  const { code, baseline, changes, problems } = await json((state) => {
    alphaChanged(state);
    state.overview = (text) => text.replace('Warframe Hotfix', 'Hotfix');
  });
  assert.equal(code, EXIT.unreachable);
  assert.equal(baseline, undefined);
  assert.deepEqual(changes.map(({ name }) => name), ['Alpha Page']);
  assert.deepEqual(problems.map(({ source }) => source), ['versions']);
  assert.match(problems[0].problem, /names no target version/);
});

test('after a maxlag answer the wiki is asked again five seconds later', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const answers = [{ error: { code: 'maxlag', info: 'lagged' } }, { query: { pages: [] } }];
  let asked = 0;
  const get = async () => ({ bytes: JSON.stringify(answers[asked++]) });
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  const result = wikiApi(get, {});
  await settle();
  t.mock.timers.tick(4999);
  await settle();
  assert.equal(asked, 1);
  t.mock.timers.tick(1);
  assert.deepEqual(await result, { pages: [] });
  assert.equal(asked, 2);
});

test('--since leaves out older changes', async () => {
  const older = await json(alphaChanged, [], ['--since', '2026-12-30']);
  assert.deepEqual([older.code, older.changes.length, older.omitted], [EXIT.same, 0, 1]);
  const newer = await json(alphaChanged, [], ['--since', '2026-12-29']);
  assert.equal(newer.changes.length, 1);
  await assert.rejects(watch(['--since', 'yesterday']), /usage/);
});

test('--diff prints both texts side by side', async () => {
  const { code, output } = await watch(['--diff', 'W:Alpha_Page'], (state) => {
    alphaChanged(state);
    state.texts = { 10: 'same\nold value\n', 12: 'same\nnew value\nmore\n' };
  });
  assert.equal(code, EXIT.changed);
  assert.match(output, / 2 old value +\| +2 new value\n/);
  assert.match(output, /\n +> +3 more\n/);
  assert.equal((await watch(['--diff', 'Beta/Sub'])).code, EXIT.same);
  await assert.rejects(watch(['--diff', 'Unknown']), /no page or module/);
});

test('long lines are wrapped, not cut', async () => {
  const words = Array.from({ length: 60 }, (_, i) => `word${i}`);
  const output = await sideBySide(words.join(' '), `${words.join(' ')} end`);
  for (const word of [...words, 'end']) assert.ok(output.includes(word));
});
