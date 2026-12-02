"""T03d (2026-12-02): the fixture round of CONTRACTS.md "T03d · Fixture round".

Historical record (README.md "Tools"); not idempotent. Run once on the fixture of ccr-659c593d-av1db8 at 096ae78:

    python3 -I data/fixtures/tools/history/t03d_2026_12_02.py

The rest of T08b-2 (W1F-V2), ruled to T03d (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 9;
open-items.md §7):

- PE drains (09 §5.2, EC-09-73: where `M:Mods` and PE both carry a field, PE wins). `ExportUpgrades_en.json` of the
  fetch cache (`ExportUpgrades_en.json!00_iIR9VcbRzLg4-0-6Yn7IrA`, sha256 df5c898b…ad2, Last-Modified 2026-10-22;
  the same file as research/external/cache/public-export/manifests/ExportUpgrades_en.json) differs from the fixture,
  which held the `M:Mods.BaseDrain` values, on seven `baseDrain` values: Point Strike 2 → 4, Vital Sense 2 → 4,
  Infected Clip 4 → 6, Barrel Diffusion 4 → 6, Split Chamber 4 → 10, Rupture 2 → 4, Rifle Aptitude 2 → 4. The
  comparison covered every item of the fixture (base and extra/T10.json) on `baseDrain`, `fusionLimit` and
  `polarity`; the only other difference is Charged Chamber's `fusionLimit` 3 where the fixture held `M:Mods.MaxRank` 5
  (EC-09-73 names it: "Reach and Charged Chamber maximum rank 5 vs 3"), and PE's levelStats (+10/+20/+30/+40 %
  Damage on first shot in Magazine) are E-9.13 with x_max 0.40 and R = 3, so `max_rank` becomes 3 (the effect's
  maximum 0.40 is unchanged).
- Braton scenario (`scenarios/braton_prime_lancer_l100_sp.json`, Braton Prime with no innate polarity, capacity 60,
  T-35 `any_forma`), re-derived with E-9.12 ξ(r) = baseDrain + r, E-9.14 (a matching polarity halves, rounding up) and
  the E-9.19 minimum: drains at maximum rank, before → after (Madurai unless named):
      Serration 4+10 = 14, Split Chamber 4+5 = 9 → 10+5 = 15, Point Strike 2+5 = 7 → 4+5 = 9,
      Vital Sense 2+5 = 7 → 4+5 = 9, Infected Clip (Naramon) 4+5 = 9 → 6+5 = 11, Stormbringer (Naramon) 6+5 = 11,
      Primed Bane of Grineer 4+10 = 14, Speed Trigger 4+5 = 9
  Unpolarized U: 80 → 92. A Forma on a slot saves ξ − ceil(ξ/2): 14 → 7, 15 → 7, 11 → 5, 9 → 4, 7 → 3.
  Before: 80 − 60 = 20 needs 7 + 7 + 5 + 4 = 23 (3 Forma give 19): 4 Forma, U = 57.
  After: 92 − 60 = 32; the savings sorted are 7, 7, 7, 5, 5, 4, 4, 4; 5 Forma give 31 < 32, 6 give 35: 6 Forma,
  U = 92 − 35 = 57. (TV-09-02 (a) reaches the same 6 Forma and U = 57 with a build that differs by one drain:
  Galvanized Chamber 16 where this scenario has Split Chamber 15, so U 93 and savings 8, 7, 7, 5, 5, 4, 4, 4.) Asserted by
  `crates/wfd-data/tests/legality.rs::braton_scenario_capacity_follows_the_pe_drains`; TV-09-01 and TV-09-02 build
  their own records with these PE drains (spec_vectors_09.rs) and are unchanged.
- Categories (09 §3.1 E-9.4, chain(W) per `M:Weapons` Slot / Class; W:Mod/Compatibility L4-201). Two rows are
  appended to `Rules.categories` (bits 19 and 20, so no existing bit moves): `Assault Rifle` and `Exalted Weapon`
  (`M:Mods` Type strings; `data/curated/rules/categories.toml` names both). Torid (`M:Weapons` Primary / Launcher)
  gets Primary, Rifle, Assault Rifle (it held Primary only); the other Primary / Rifle weapons of the fixture (Braton
  Prime, Kuva Karak, Gorgon, Amprex, Acceltra, Stahlta) get Assault Rifle, which the row did not exist for; Glory
  (`M:Weapons` Secondary / Exalted Weapon) gets Pistol, Exalted Weapon (it held none, so no mod fit it). Bows, the
  Rubico and the Arca Plasmor already carry their full chain. Each weapon cites the chain row in
  `provenance.sources` (group `categories`).
- manifest.json: `data_version` fixture-mini.8; the `ExportUpgrades_en.json` source's revision names the snapshot
  compared above (index line, Last-Modified, sha256) instead of the cache directory of 2026-11-23.
- Made by hand with this script (README.md "Tools"): the `SOURCES.md` rows of the eight mods cite
  `pe:ExportUpgrades#<uniqueName>` as the records do, the weapon rows and the `categories` line of "Rules" cite the
  chain rows, and README.md's Durations note.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..'))
import fixture_io as fx  # noqa: E402

PE = 'pe:ExportUpgrades#'
MODS = '/Lotus/Upgrades/Mods/'

# ---- PE drains (EC-09-73) ------------------------------------------------------------------------------------------
# uniqueName: (name, M:Mods BaseDrain held by the fixture, PE baseDrain)
DRAINS = {
    MODS + 'Rifle/WeaponCritChanceMod': ('Point Strike', 2, 4),
    MODS + 'Rifle/WeaponCritDamageMod': ('Vital Sense', 2, 4),
    MODS + 'Rifle/WeaponToxinDamageMod': ('Infected Clip', 4, 6),
    MODS + 'Pistol/WeaponFireIterationsMod': ('Barrel Diffusion', 4, 6),
    MODS + 'Rifle/WeaponFireIterationsMod': ('Split Chamber', 4, 10),
    MODS + 'Rifle/WeaponImpactDamageMod': ('Rupture', 2, 4),
    MODS + 'Rifle/WeaponStunChanceMod': ('Rifle Aptitude', 2, 4),
}

b = fx.load()
for un, (name, old, new) in DRAINS.items():
    it = fx.item(b, un)
    assert b.names[it['name']] == name, (un, b.names[it['name']])
    assert it['base_drain'] == old, (un, it['base_drain'])
    it['base_drain'] = new
    it['sources'] = it['sources'] + [f'{PE}{un} (baseDrain {new}; EC-09-73: PE wins over M:Mods BaseDrain {old})']

cc = fx.item(b, MODS + 'Rifle/SniperReloadDamageMod')
assert b.names[cc['name']] == 'Charged Chamber'
assert cc['max_rank'] == 5 and cc['base_drain'] == 6, cc
assert [e['value'] for e in cc['effects']] == [{'bind': 'n1%', 'max': 0.4}], cc['effects']
cc['max_rank'] = 3
cc['sources'] = cc['sources'] + [
    f'{PE}{MODS}Rifle/SniperReloadDamageMod (fusionLimit 3, levelStats +10/+20/+30/+40 %; '
    'EC-09-73: PE wins over M:Mods MaxRank 5)'
]

# ---- Categories (09 §3.1) ------------------------------------------------------------------------------------------
cats = b.rules['categories']
names = [c['name'] for c in cats]
assert 'Assault Rifle' not in names and 'Exalted Weapon' not in names, names
assert [c['bit'] for c in cats] == list(range(len(cats))), cats
cats.append({'bit': len(cats), 'name': 'Assault Rifle'})
cats.append({'bit': len(cats), 'name': 'Exalted Weapon'})
bit = {c['name']: c['bit'] for c in cats}
assert (bit['Assault Rifle'], bit['Exalted Weapon']) == (19, 20), bit


def chain(names_):
    return sorted(bit[n] for n in names_)


CHAIN_SRC = '09 §3.1 E-9.4 chain(W) (W:Mod/Compatibility L4-201), {row}: {chain}; M:Weapons {where} Class "{cls}"'
RIFLE = ['Primary', 'Rifle', 'Assault Rifle']
# uniqueName suffix: (wiki module, wiki entry, Class, categories held, new chain)
CHAINS = {
    'ClanTech/Bio/BioWeapon': ('primary', 'Torid', 'Launcher', ['Primary'], RIFLE),
    'Tenno/Rifle/BratonPrime': ('primary', 'Braton Prime', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'KuvaLich/LongGuns/Karak/KuvaKarak': ('primary', 'Kuva Karak', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'Tenno/Rifle/HeavyRifle': ('primary', 'Gorgon', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'ChainLightningGun/ChainLightningRifle': ('primary', 'Amprex', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'SapientPrimary/SapientPrimaryWeapon': ('primary', 'Acceltra', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'CrpRubanRifle/CrpRubanRifle': ('primary', 'Stahlta', 'Rifle', ['Primary', 'Rifle'], RIFLE),
    'Choir/ChoirEruptWeapon': ('secondary', 'Glory', 'Exalted Weapon', [], ['Pistol', 'Exalted Weapon']),
}
ROW = {'Launcher': 'Primary / Launcher', 'Rifle': 'Primary / Rifle', 'Exalted Weapon': 'Secondary / Exalted Weapon'}
done = set()
for w in fx.all_weapons(b):
    for suffix, (module, entry, cls, held, new) in CHAINS.items():
        if not w['unique_name'].endswith('/' + suffix):
            continue
        assert b.names[w['name']] == entry, (suffix, b.names[w['name']])
        assert w['categories'] == chain(held), (suffix, w['categories'])
        w['categories'] = chain(new)
        w['provenance']['sources'].append({
            'group': 'categories',
            'revision': '-',
            'source': CHAIN_SRC.format(row=ROW[cls], chain=', '.join(new),
                                       where=f'(Module:Weapons/data/{module}#{entry})', cls=cls),
        })
        done.add(suffix)
assert done == set(CHAINS), set(CHAINS) - done
# Every other fixture weapon of a Primary / Rifle-class chain already holds it.
for w in b.weapons['primary']:
    if w['class'] in ('rifle', 'launcher'):
        assert w['categories'] == chain(RIFLE), w['unique_name']

fx.save(b)

man = fx.rd('manifest.json')
assert man['data_version'] == 'fixture-mini.7', man['data_version']
man['data_version'] = 'fixture-mini.8'
# The ExportUpgrades source is the snapshot this round compared (it held the 2026-11-23 cache's directory name).
src = [x for x in man['sources'] if x['id'] == 'ExportUpgrades_en.json']
assert len(src) == 1 and src[0]['revision'] == 'research/external/cache/public-export (2026-11-23)', src
src[0]['revision'] = ('content.warframe.com PublicExport/Manifest/ExportUpgrades_en.json!00_iIR9VcbRzLg4-0-6Yn7IrA '
                      '(Last-Modified 2026-10-22T18:32:53Z, '
                      'sha256 df5c898b3e4b8574b9a2c39170c8a8756ba75d6caec1317d260b9aee49105ad2)')
fx.wr('manifest.json', man)
