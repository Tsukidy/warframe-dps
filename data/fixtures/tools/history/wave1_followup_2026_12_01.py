"""Wave-1 follow-up fixes (2026-12-01): the fixture edits of CONTRACTS.md "Wave-1 follow-up fixes (docs and data)".

Historical record (README.md "Tools"); not idempotent. Run once on the fixture of ccr-659c593d-av1db8 at 98df83f:

    python3 -I data/fixtures/tools/history/wave1_followup_2026_12_01.py

Item ids are those of docs/project/inputs/wave1-followup-review.json (manager ruling "2026-12-01 · Manager · Rulings
on wave 1").

- T04-1 / T08b-2 (Blind Justice tag): the stance `KatanaCmbThreeMeleeTree` gets `compat.tags` [NIKANAS_STANCE].
  09 E-9.8 matches a stance by tag only, so without it the record fits no weapon. Source: `Module:Mods/data` entry
  "Blind Justice", `CompatibilityTags = { "NIKANAS_STANCE" }` (the revision of manifest.json). `Rules.tags` already
  has the tag (id 5).
- open-items.md §4b (pass-3 tail finding), Nourish (`wfd:buff/nourish`, key 3604): the Viral line carries
  `dot_scaling = false`: 03 §9.3 names Nourish (Viral) among the bonuses outside E^dot, and so does the
  `Effect.dot_scaling` doc (effect.rs; the DC-11 rule of Electric Shield, P3-3 of the Mandonel field). No numeric
  effect today (Viral has no DoT).
- manifest.json: `data_version` fixture-mini.6. `fx.save` recomputes `manifest.coverage` with the corrected
  `coverage.py` (base item files only; the loader adds `extra/T10.json`'s six items), so the coverage is unchanged.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..'))
import fixture_io as fx  # noqa: E402

b = fx.load()

# ---- T04-1 / T08b-2 Blind Justice ------------------------------------------------------------------------------------
tag = [t['id'] for t in b.rules['tags'] if t['name'] == 'NIKANAS_STANCE']
assert len(tag) == 1, tag
bj = fx.item(b, '/Lotus/Weapons/Tenno/Melee/MeleeTrees/KatanaCmbThreeMeleeTree')
assert bj['compat']['tags'] == [], 'already applied'
bj['compat']['tags'] = tag
bj['sources'] = bj['sources'] + ['wiki:Module:Mods/data#Blind Justice CompatibilityTags (09 E-9.8)']

# ---- open-items.md §4b Nourish ---------------------------------------------------------------------------------
nr = fx.item(b, 'wfd:buff/nourish')
els = [e for e in nr['effects'] if 'element' in e]
assert [e['element'] for e in els] == ['VIR'], els
vir = els[0]
assert 'dot_scaling' not in vir, 'already applied'
vir['dot_scaling'] = False
nr['sources'] = nr['sources'] + ['03 §9.3 (Nourish outside E^dot)']

fx.save(b)

man = fx.rd('manifest.json')
assert man['data_version'] == 'fixture-mini.5', man['data_version']
man['data_version'] = 'fixture-mini.6'
fx.wr('manifest.json', man)
