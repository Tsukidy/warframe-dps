// Reads the cell values of a spreadsheet export. Google orders the contents of the file differently in every export, so only
// a hash over the values, not over the file, shows whether a sheet changed.
import { createHash } from 'node:crypto';
import { inflateRawSync } from 'node:zlib';

/** The files in a zip archive as Map(name -> Buffer). */
function unzip(bytes) {
  const end = bytes.lastIndexOf('PK\x05\x06', undefined, 'latin1');
  if (end < 0) throw new Error('not a zip archive');
  const files = new Map();
  let at = bytes.readUInt32LE(end + 16);
  for (let left = bytes.readUInt16LE(end + 10); left > 0; left -= 1) {
    const method = bytes.readUInt16LE(at + 10);
    const size = bytes.readUInt32LE(at + 20);
    const nameLength = bytes.readUInt16LE(at + 28);
    const name = bytes.toString('utf8', at + 46, at + 46 + nameLength);
    const local = bytes.readUInt32LE(at + 42);
    const start = local + 30 + bytes.readUInt16LE(local + 26) + bytes.readUInt16LE(local + 28);
    const data = bytes.subarray(start, start + size);
    if (method !== 0 && method !== 8) throw new Error(`zip method ${method} of ${name} is not supported`);
    files.set(name, method === 8 ? inflateRawSync(data) : data);
    at += 46 + nameLength + bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
  }
  return files;
}

const attribute = (tag, name) => tag.match(new RegExp(`\\s${name}="([^"]*)"`))?.[1];
const text = (xml) => [...xml.matchAll(/<t(?:\s[^>]*)?>([^<]*)<\/t>/g)].map((match) => match[1]).join('');

/** One line per tab and per cell that has a value: the reference and the value, still XML-escaped. */
export function cellLines(bytes) {
  const files = unzip(bytes);
  const read = (name) => files.get(name)?.toString('utf8');
  const workbook = read('xl/workbook.xml');
  const relations = read('xl/_rels/workbook.xml.rels');
  if (!workbook || !relations) throw new Error('not a spreadsheet export');

  const targets = new Map([...relations.matchAll(/<Relationship\s[^>]*>/g)]
    .map(([tag]) => [attribute(tag, 'Id'), attribute(tag, 'Target')]));
  const strings = [...(read('xl/sharedStrings.xml') ?? '').matchAll(/<si>([\s\S]*?)<\/si>/g)].map((match) => text(match[1]));

  const lines = [];
  for (const [tag] of workbook.matchAll(/<sheet\s[^>]*>/g)) {
    const sheet = read(`xl/${targets.get(attribute(tag, 'r:id'))}`);
    if (sheet === undefined) throw new Error(`tab ${attribute(tag, 'name')} is missing in the export`);
    lines.push(`tab ${attribute(tag, 'name')}`);
    for (const [, head, body] of sheet.matchAll(/<c(\s[^>]*[^/])>([\s\S]*?)<\/c>/g)) {
      const raw = body.match(/<v>([^<]*)<\/v>/)?.[1];
      const value = attribute(head, 't') === 's' ? strings[Number(raw)] : (raw ?? text(body));
      if (value) lines.push(`${attribute(head, 'r')}\t${value}`);
    }
  }
  return lines;
}

export const cellsHash = (bytes) => createHash('sha256').update(cellLines(bytes).join('\n')).digest('hex');
