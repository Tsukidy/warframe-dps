"""T13 (2026-12-02): the fixture edit of CONTRACTS.md "T13 · Engine resolve (ST-1..ST-7) and assembly".

Historical record (README.md "Tools"); not idempotent. Run once on the fixture of ccr-659c593d-av1db8 at c1c556b:

    python3 -I data/fixtures/tools/history/t13_2026_12_02.py

- T08b-2 (rest), carried to T13 (work-breakdown.md T13 "Carried from wave 1"; open-items.md §7): `MeleeData.fr_base`
  holds FR_w, the E-7.1 snap of the source fire rate (07 E-7.1: k = round(60·FR_src), FR_w = k/60 when
  |FR_src − k/60| ≤ 0.005 for a wiki value; `MeleeData.fr_base` doc "the pipeline applies it"). The fixture held the
  unsnapped wiki values: Nikana Prime 1.08 → 65/60, Machete 0.917 → 55/60, and the Telos Boltace's 1.08 → 65/60 by
  the same rule. The Normal Attack's data `FireRate` (`Attack.fire.rate`), the FR_src of E-7.1 ("D:<weapon> Normal
  Attack FireRate"), takes the same snap, so `fire.rate` of a Normal Attack holds FR_w on every melee weapon as it
  does on an assembled zaw (07 E-7.42), and the `cycle_loop` T_cyc of 07 §8.1 ("1/AS with E-7.2 on the attack's data
  FireRate") runs at FR_w. T08b's unit tests that asserted 1/1.08 on the fixture value assert 60/65 (the approved
  edit of open-items.md §7). The other attacks keep their data FireRate (the `data_attack_loop` rate of 07 §8.1).
- manifest.json: `data_version` fixture-mini.7.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..'))
import fixture_io as fx  # noqa: E402

GRID = 60.0
TOL = 0.005

b = fx.load()
snapped = {}
for w in b.weapons['melee']:
    md = w.get('melee')
    if not md:
        continue
    fr = md['fr_base']
    k = round(GRID * fr)
    if abs(fr - k / GRID) <= TOL and fr != k / GRID:
        md['fr_base'] = k / GRID
        snapped[w['unique_name'].split('/')[-1]] = (fr, k)
        normal = [a for a in w['attacks'] if 'normal' in a['roles']]
        assert len(normal) == 1, w['unique_name']
        assert normal[0]['fire']['rate'] == fr, (w['unique_name'], normal[0]['fire']['rate'])
        normal[0]['fire']['rate'] = k / GRID
assert snapped == {
    'PrimeNikana': (1.08, 65),
    'Machete': (0.917, 55),
    'AHBoltace': (1.08, 65),
}, snapped

fx.save(b)

man = fx.rd('manifest.json')
assert man['data_version'] == 'fixture-mini.6', man['data_version']
man['data_version'] = 'fixture-mini.7'
fx.wr('manifest.json', man)
