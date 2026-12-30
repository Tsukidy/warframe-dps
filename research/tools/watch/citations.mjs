// Finds which sections of the spec and which data records cite a source.
import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import path from 'node:path';
import { watchedPages } from './sources.mjs';

const PLACEHOLDER = /[<>*{}[\]|]/;
const WEAPON_SLOTS = /^`?\s+(primary|secondary|melee|modular|archwing|companion|misc|railjack)\b/;

const normalize = (name) => {
  const joined = name.trim().replace(/[\s_]+/g, '_');
  return joined.charAt(0).toUpperCase() + joined.slice(1);
};

/** Short keys of the spec for modules; each document defines its own (02, 04, 05 §1, 06, 07, 09 §1). */
const MODULE_KEYS = { infobox: 'Enemies/infobox', dt: 'DamageTypes/data' };
const RENDERERS_OF_07 = new Set(['Stances', 'Modular']);

export class Resolver {
  constructor(manifest) {
    this.pages = new Map();
    this.modules = [];
    for (const { source, title } of watchedPages(manifest)) {
      if (source === 'wiki') this.pages.set(normalize(title), title);
      else this.modules.push(title.replace(/^Module:/, ''));
    }
    for (const [from, to] of Object.entries(manifest.wiki?.redirects ?? {})) {
      const title = this.pages.get(normalize(to));
      if (title) this.pages.set(normalize(from), title);
    }
  }

  /** The title for a page name as people write it; undefined when the manifest has none. */
  page(raw) {
    const name = raw.replace(/[#§@].*$/, '');
    return this.pages.get(normalize(name))
      ?? this.pages.get(normalize(name.replace(/[\s_,:]+(?:L|lines?[\s_]*)\d.*$/i, '')));
  }

  /** The longest page name at the start of running text, where nothing marks the end of the name. */
  pageAtStart(text) {
    const rest = text.replace(/[`"|\]#§@].*$/, '');
    for (let end = rest.length; end > 0; end -= 1) {
      if (/[\w(]/.test(rest[end] ?? ' ') || /\s/.test(rest[end - 1])) continue;
      const title = this.pages.get(normalize(rest.slice(0, end)));
      if (title) return title;
    }
    return undefined;
  }

  /** `X/data` stands for its submodules too, because the spec cites the whole data set by that name. */
  module(name) {
    const open = name.match(/^(.*\/)(?:<[^>]*>|\*)?$/);
    return this.modules
      .filter((module) => (open ? module.startsWith(open[1]) : module === name || (name.endsWith('/data') && module.startsWith(`${name}/`))))
      .map((module) => `Module:${module}`);
  }

  shortModule(name, document, after) {
    if (name.endsWith('.lua')) return this.module(name.slice(0, -4));
    const key = name.replace(/\..*$/, ''); // `M:Mods.Type` is a field of `M:Mods`
    if (MODULE_KEYS[key]) return this.module(MODULE_KEYS[key]);
    if (key === 'enemies') return this.module('Enemies/data');
    if (key.startsWith('enemies/')) return this.module(key.replace('enemies/', 'Enemies/data/'));
    if (document.startsWith('07') && RENDERERS_OF_07.has(key)) return this.module(key);
    const slot = key === 'Weapons' && after.match(WEAPON_SLOTS)?.[1];
    if (slot) return this.module(`Weapons/data/${slot}`);
    const data = this.module(`${key}/data`);
    return data.length ? data : this.module(key);
  }
}

const EXPORT_KEYS = { Upgrades: 'ExportUpgrades_en.json', Arcane: 'ExportRelicArcane_en.json' };

/** Yields { targets, name } for each citation in one line; targets is empty when the name is not in the manifest. */
function* citationsIn(line, document, resolver, sheetCodes) {
  for (const match of line.matchAll(/(?<![\w-])(W|M|Module|D|PE|DS):(?=[\w<])/g)) {
    const kind = match[1];
    const start = match.index + match[0].length;
    const rest = line.slice(start);
    const quote = line[match.index - 1];
    const end = quote === '`' || quote === '"' || quote === "'" ? rest.indexOf(quote) : -1;
    const quoted = end >= 0 ? rest.slice(0, end) : null;

    if (kind === 'W') {
      const title = quoted === null ? resolver.pageAtStart(rest) : resolver.page(quoted);
      const name = (quoted ?? rest.match(/^[^\s`"|;,\]]*/)[0].replace(/[.:)]+$/, '')).replace(/[#§].*$/, '').trim();
      if (title) yield { targets: [title], name };
      else if (name && !PLACEHOLDER.test(name)) yield { targets: [], name: `W:${name}` };
    } else if (kind === 'M' || kind === 'Module') {
      const name = rest.match(/^[\w/.<>*]*/)[0].replace(/\.+$/, '');
      const after = rest.slice(name.length);
      const targets = kind === 'Module' ? resolver.module(name) : resolver.shortModule(name, document, after);
      yield { targets, name: `${kind}:${name}` };
    } else if (kind === 'D') {
      // `D:<weapon>` is a weapon record, `D:Stances` and `D:Modular` are data modules (06 and 07, citation keys).
      // Without a closing quote on the line the first word is enough, because every weapon leads to the same module.
      const name = quoted ?? rest.match(/^[\w<>]+/)[0];
      const special = name === 'Stances' || name === 'Modular';
      yield { targets: resolver.module(special ? `${name}/data` : 'Weapons/data'), name: `D:${name}` };
    } else if (kind === 'PE') {
      const name = rest.match(/^\w*/)[0];
      yield { targets: [EXPORT_KEYS[name] ?? 'ExportWeapons_en.json'], name: `PE:${name}` };
    } else if (kind === 'DS') {
      if (/^wfcd\b/.test(rest)) yield { targets: ['wfcd'], name: 'DS:wfcd' };
      else if (/^pe\b/.test(rest)) yield { targets: ['public-export'], name: 'DS:pe' };
    }
  }
  for (const code of sheetCodes) {
    if (new RegExp(`(?<![\\w-])${code}(?:\\d+(?:\\.\\d+)?)?\\b`).test(line)) yield { targets: [`sheet ${code}`], name: code };
  }
}

/** The strings of the `sources = [...]` arrays of a TOML file, with their line numbers. */
export function* tomlSources(text) {
  const array = /^[ \t]*sources\s*=\s*\[((?:\s|,|#[^\n]*|"(?:[^"\\\n]|\\.)*"|'[^'\n]*')*)\]/gm;
  for (const match of text.matchAll(array)) {
    const bodyStart = match.index + match[0].indexOf('[') + 1;
    for (const item of match[1].matchAll(/#[^\n]*|"(?:[^"\\\n]|\\.)*"|'[^'\n]*'/g)) {
      if (item[0].startsWith('#')) continue;
      yield { value: item[0], line: text.slice(0, bodyStart + item.index).split('\n').length };
    }
  }
}

/** Returns { places: Map(target -> [{ file, section, line }]), unmatched: Map(name -> [{ file, line }]) }. */
export async function collectCitations(root, manifest, sheetCodes) {
  const resolver = new Resolver(manifest);
  const places = new Map();
  const unmatched = new Map();
  const add = (map, key, place) => {
    if (!map.has(key)) map.set(key, []);
    const list = map.get(key);
    if (!list.some(({ file, line }) => file === place.file && line === place.line)) list.push(place);
  };
  const scan = (line, document, place) => {
    for (const { targets, name } of citationsIn(line, document, resolver, sheetCodes)) {
      if (!targets.length) add(unmatched, name, place);
      for (const target of targets) add(places, target, place);
    }
  };

  const spec = path.join(root, 'docs/mechanics');
  for (const document of (await readdir(spec)).filter((name) => name.endsWith('.md')).sort()) {
    let section = 'top';
    let fenced = false;
    for (const [index, line] of (await readFile(path.join(spec, document), 'utf8')).split('\n').entries()) {
      if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
      const heading = !fenced && line.match(/^##+\s+(.*?)\s*$/)?.[1];
      if (heading) {
        const number = heading.match(/^(\d+(?:\.\d+)*[a-z]?)\.?\s/)?.[1];
        section = number ? `§${number}` : `"${heading}"`;
      }
      scan(line, document, { file: `docs/mechanics/${document}`, section, line: index + 1 });
    }
  }

  const curated = path.join(root, 'data/curated');
  if (existsSync(curated)) {
    for (const name of (await readdir(curated, { recursive: true })).filter((file) => file.endsWith('.toml')).sort()) {
      const file = `data/curated/${name.split(path.sep).join('/')}`;
      for (const { value, line } of tomlSources(await readFile(path.join(curated, name), 'utf8'))) {
        scan(value, '', { file, section: null, line });
      }
    }
  }
  return { places, unmatched, resolver };
}
