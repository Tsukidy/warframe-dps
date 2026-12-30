// Prints the result of a run as Markdown.

/** Wiki comments are written by strangers: one line, and no Markdown. */
const quote = (text) => `"${text.replace(/\s+/g, ' ').trim().replace(/[\\`*_[\]<>|]/g, '\\$&')}"`;
const signed = (number) => `${number < 0 ? '-' : '+'}${Math.abs(number)}`;
const plural = (count, word) => `${count} ${word}${count === 1 ? '' : 's'}`;
const MAX_COMMENTS = 8;
const MAX_NAMES = 5;

const KEYS = { wiki: 'W:', modules: '', sheets: 'sheet ', wfcd: 'WFCD ', 'public-export': '' };

function describe(change) {
  if (change.gone) return ['the page no longer exists under this name'];
  if (change.source === 'wfcd') return [`${change.from} -> ${change.to}`];
  if (change.source === 'public-export') {
    return [`index${change.date ? ` of ${change.date}` : ''}; changed files: ${change.files.join(', ')}`];
  }
  if (change.source === 'sheets') {
    return [change.proof === 'cells'
      ? `cell values differ from the export of ${change.pinned}`
      : `the file differs from the export of ${change.pinned}; a hint only, because every export has another hash`];
  }
  const comments = change.edits.filter((edit) => edit.comment).map((edit) => `${edit.date} ${quote(edit.comment)}`);
  const more = comments.length - MAX_COMMENTS;
  return [
    `${plural(change.edits.length, 'edit')}, the newest on ${change.date}; ${signed(change.bytes)} bytes; `
      + `revision ${change.from} -> ${change.to} (${change.diff})`,
    comments.length
      ? `comments: ${comments.slice(0, MAX_COMMENTS).join('; ')}${more > 0 ? `; and ${more} more (--json)` : ''}`
      : 'no comments',
  ];
}

/** "`05` §5.1 (L10, L12), §5.2 (L30); `07` §7.1 (L99)" */
function sections(places) {
  const files = Map.groupBy(places, (place) => place.file);
  return [...files].map(([file, inFile]) => {
    const name = file.replace(/^.*\/(?:(\d\d)-.*|(.*)\.md)$/, '$1$2');
    const list = [...Map.groupBy(inFile, (place) => place.section)]
      .map(([section, lines]) => `${section} (${lines.map(({ line }) => `L${line}`).join(', ')})`);
    return `\`${name}\` ${list.join(', ')}`;
  }).join('; ');
}

export function toMarkdown(result) {
  const { versions, changes, unmatched, problems, omitted } = result;
  const out = [`# Source watch, ${result.date}`, ''];
  out.push(`Compared with \`research/tools/manifest.json\`: ${result.watched.wiki} wiki pages, ${result.watched.modules} modules, `
    + `${result.watched.sheets} spreadsheets, WFCD and the Public Export. Baseline of the spec: ${result.baseline ?? 'not found'}.`);
  if (result.since) out.push('', `Changes before ${result.since} are left out: ${omitted}.`);

  out.push('', `## Versions after the baseline: ${versions.length}`, '');
  if (problems.some(({ source }) => source === 'versions')) out.push('Not checked, see the end.');
  else if (!versions.length) out.push('None.');
  for (const { name, date, link } of versions) out.push(`- **${name}** (${date}): ${link}`);

  out.push('', `## Changed sources: ${changes.length}`);
  if (!changes.length) out.push('', problems.length ? 'None among those that were checked.' : 'None.');
  for (const change of changes) {
    const { spec, records } = change;
    out.push('', `### ${KEYS[change.source]}${change.name}: cited in ${plural(spec.length + records.length, 'place')}`, '');
    for (const line of describe(change)) out.push(`- ${line}`);
    if (spec.length) out.push(`- spec: ${sections(spec)}`);
    if (records.length) out.push(`- records: ${[...new Set(records.map(({ file }) => `\`${file}\``))].join(', ')}`);
  }

  out.push('', `## Cited names without an entry in the manifest: ${unmatched.length}`, '');
  if (!unmatched.length) out.push('None.');
  for (const { name, places } of unmatched) {
    out.push(`- \`${name}\`: ${places.map(({ file, line }) => `${file}:${line}`).join(', ')}`);
  }

  out.push('', `## Could not be checked: ${problems.length}`, '');
  if (!problems.length) out.push('None.');
  for (const { source, names, problem } of problems) {
    const rest = names.length - MAX_NAMES;
    out.push(`- ${source}: ${names.slice(0, MAX_NAMES).join(', ')}${rest > 0 ? ` and ${rest} more (--json)` : ''}: ${problem}`);
  }
  return `${out.join('\n')}\n`;
}
