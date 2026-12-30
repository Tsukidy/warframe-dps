// The old and the new text of a page side by side.
import { spawnSync } from 'node:child_process';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';

const WIDTH = 78;

/** Splits a line into pieces of the column width; no text is cut off. */
function wrap(text) {
  const pieces = [];
  let rest = text.replaceAll('\t', '  ');
  while (rest.length > WIDTH) {
    const space = rest.lastIndexOf(' ', WIDTH);
    const end = space > WIDTH / 2 ? space + 1 : WIDTH;
    pieces.push(rest.slice(0, end));
    rest = rest.slice(end);
  }
  return [...pieces, rest];
}

function row(left, right, mark) {
  const a = left ? wrap(left.text) : [];
  const b = right ? wrap(right.text) : [];
  const out = [];
  for (let i = 0; i < Math.max(a.length, b.length); i += 1) {
    const number = (side) => (i === 0 && side ? String(side.number) : '').padStart(6);
    out.push(`${number(left)} ${(a[i] ?? '').padEnd(WIDTH)} ${mark} ${number(right)} ${b[i] ?? ''}`.trimEnd());
  }
  return out;
}

/** The changed lines with two lines of context; "|" marks a changed line, "<" one that is gone, ">" a new one. */
export async function sideBySide(oldText, newText) {
  const folder = await mkdtemp(path.join(os.tmpdir(), 'source-watch-'));
  let git;
  try {
    const files = [path.join(folder, 'old'), path.join(folder, 'new')];
    // A last line without a newline would add a remark of git to the output.
    await writeFile(files[0], `${oldText.replace(/\n$/, '')}\n`);
    await writeFile(files[1], `${newText.replace(/\n$/, '')}\n`);
    git = spawnSync('git', ['diff', '--no-index', '--no-color', '--no-ext-diff', '--text', '-U2', '--', ...files],
      { encoding: 'utf8', maxBuffer: 2 ** 28 });
  } finally {
    await rm(folder, { recursive: true });
  }
  if (git.error || git.status > 1) throw new Error(`git diff failed: ${git.error?.message ?? git.stderr}`);

  const out = [];
  let removed = [];
  let added = [];
  const flush = () => {
    for (let i = 0; i < Math.max(removed.length, added.length); i += 1) {
      const mark = !removed[i] ? '>' : !added[i] ? '<' : '|';
      out.push(...row(removed[i], added[i], mark));
    }
    removed = [];
    added = [];
  };
  let left = 0;
  let right = 0;
  for (const line of git.stdout.split('\n')) {
    const hunk = line.match(/^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/);
    if (hunk) {
      flush();
      [left, right] = [Number(hunk[1]), Number(hunk[2])];
      out.push('-'.repeat(2 * WIDTH + 17));
    } else if (left || right) {
      const text = line.slice(1);
      if (line[0] === '-') removed.push({ number: left++, text });
      else if (line[0] === '+') added.push({ number: right++, text });
      else if (line[0] === ' ') {
        flush();
        out.push(...row({ number: left++, text }, { number: right++, text }, ' '));
      }
    }
  }
  flush();
  return out.join('\n');
}
