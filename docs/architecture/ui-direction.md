Status: draft (design direction, 2026-12-28; awaiting the owner's review of the mockup)

# UI direction: a modern Warframe upgrade screen

The owner asked on 2026-12-28 for a UI "modeled to be a modern version of the warframe mod ui", with the game's own mod card art. This document
says what that means for the loadout page and the rest of the app. It proposes changes to [`frontend.md`](frontend.md) (section 8) but does not
apply them; until the owner accepts the mockup, `frontend.md` stands.

The mockup and its screenshots contain game art, so they are not in this repository. The mockup is one HTML file that opens offline.

Contents: 1 The in-game screen · 2 Loadout page · 3 Mod card · 4 Interaction · 5 Rest of the app · 6 Narrow screens · 7 Art: source, cache,
terms · 8 Changes to frontend.md · 9 Open questions

---

## 1. The in-game screen

Source: `https://wiki.warframe.com/w/Arsenal`, section Upgrade, with its screenshot `Arsenal Upgrade Screen 41.0.7.png` (a Warframe, not a
weapon), and `https://wiki.warframe.com/w/Mod`. The layout facts come from these pages; slot counts come from
[`09-build-rules.md`](../mechanics/09-build-rules.md) section 2.2.

| Place in the game | Content |
|---|---|
| Top left | "UPGRADES/EXCALIBUR [30]": page, item, rank |
| Left column | Capacity as "left/total" with a gauge; below it the stats, with old value, arrow and new value in green or red |
| Top centre | Tabs Config A, B, C |
| Centre | Special slots in a row of their own (aura, stance, exilus), then two rows of four general slots |
| Right | Arcane slots |
| Bottom | Search on the left, category icons in the centre (all, exilus, one per polarity), sort on the right, then the mod collection |
| Bottom right | Actions (auto install, polarization, swap polarity and others), Mods, Remove All, Back |

In a slot and in the collection the game shows a **wide, short card**: art, name, drain and polarity, rank pips. The tall card with the
effect text is the full view. A matching polarity turns the drain green, a mismatch turns it red.

The exilus slot is "either at the top or to the right of the Upgrade screen depending on the item". No screenshot of a weapon's
upgrade screen was found on the wiki, so its place on a primary weapon is UNVERIFIED. The mockup puts it at the top.

---

## 2. Loadout page, region by region (1280 px and wider)

| Region | In the game | Ours |
|---|---|---|
| Header | Title, top left | Same title style. Adds pages, Undo, Redo, Pin this build, Share |
| Results strip | None | Full width under the header; stays visible while the page scrolls. Damage per second, change against the pinned build, damage before reloading, average shot, time to kill, damage split by type |
| Left column | Capacity, stats | Weapon picker, capacity, stats as "base ▸ modded", then "Warframe and buffs" as one line that opens |
| Centre, top | Config tabs | Same tabs; on the right Polarize, Remove all, Optimize build |
| Centre, special row | Aura or stance, exilus | Weapon picture, exilus slot, arcane |
| Centre, grid | 2 rows of 4 | Same, with slot numbers 1 to 8 because the order decides how elements combine |
| Under the grid | None | One line that spells out the element result; the Incarnon evolutions; the weapon behaviour panel as one line |
| Right column | Arcanes | Target enemy, then the selected mod as a full card with what it adds in this build |
| Bottom | Search, categories, sort, collection | Same places. Each card also shows the damage change for the selected slot |

"Optimize build" stands where players look for the game's Auto Install, and does that job properly.

**Slots by weapon class** (09 section 2.2 decides; the page draws what the server's slot layout says):

- primary, secondary: exilus in the special row;
- melee: stance, then exilus, in the special row, as aura and exilus stand in the game. The combo selector goes under the stance;
- pseudo-exalted melee: stance only. Fixed stances are shown locked;
- archgun: no exilus, two arcanes. Archmelee and robotic weapons: no special slot and no arcane, so the row is left out;
- kitgun and zaw: a second arcane, and the part pickers under the weapon picker.

**Weapon behaviour panel.** Collapsed, it is the one line of document 10 section 7.1. Opened, it expands in place under the grid at the width of
the centre column and pushes the collection down.

---

## 3. Mod card

One component in two shapes. All lengths scale with the card's own width (container units), so the same card works at 150 and at 230 px.

| Part | Wide card (slot, collection) | Full card (selected mod) | Origin |
|---|---|---|---|
| Picture | Cropped to the middle | Whole | Game art |
| Frame, top and bottom | Yes | Yes | Game art, by rarity or family |
| Background, compatibility tab | No | Yes | Game art, our text |
| Rank pips | Yes | Yes | Game art |
| Polarity, exilus and damage-type symbols | Yes | Yes | Game art, recoloured where they carry a state |
| Dark gradient behind the text | Yes | No | Ours |
| Name | Yes | Yes | Our text, in the rarity colour |
| Drain | Yes | Yes | Our text; green on a match, red on a mismatch |
| Effect line | Short form, one line | Full text beside the card | Ours; the game's wide card has none |
| Slot number | In slots 1 to 8 | No | Ours |
| Damage change | Under collection cards | Beside the card | Ours |

Frame sets that exist as separate images: common, uncommon, rare, legendary, riven, amalgam, galvanized, archon. Families without a set
(for example Umbra or set mods, which add an emblem) use their rarity frame until an emblem image is found.

Rules:

- Text is always real text over the picture, never part of an image. It stays searchable, translatable and readable by a screen reader.
- Colour is never the only signal: a mismatch also raises the shown drain, and a card that cannot be used says why under it.
- The short effect line has to fit. Long effects need an authored or generated short form; the full text is one selection away.
- Without art (offline, first start, tests) the same card is drawn with a plain gradient and a drawn border in the rarity colour.

---

## 4. Interaction

- **Selecting a slot** marks it blue, fills the selected-mod panel and re-ranks the collection for that slot.
- **Adding a mod:** drag it to a slot, or select a slot and click the mod. Dragging a mod from slot to slot swaps them.
- **Keyboard:** arrows move between slots, Enter selects, Delete empties, Ctrl+Z and Ctrl+Shift+Z undo and redo. The full set is in `frontend.md`
  section 11.
- **Damage change per collection card.** Default sort "damage in this slot". It needs one calculation per legal mod for the selected
  slot. `/api/candidates` is the natural place; the time budget has to be checked before a ticket promises it.
- **Over capacity** never blocks. The gauge turns red and says by how much; each collection card warns before it is used.
- **Mods that exclude each other** are greyed and moved to the end, with the reason ("Not with Serration").

---

## 5. The rest of the app

**Colour** (replaces the dark column of `frontend.md` section 10):

| Token | Value | Use |
|---|---|---|
| background | `#0b0d14`, lit to `#20263a` behind the slots | page |
| panel, raised panel | `#12151f`, `#1a1e2b` | panels |
| line, gold line | `#2d3243`, `#6d5f3d` | borders, dividers under the header and above the collection |
| text 1, 2, 3 | `#ece8dc`, `#b3b3bd`, `#8e909e` | text |
| gold, light gold | `#dcc07c`, `#f6e4b0` | titles, active tab, main button, headline number |
| blue | `#6cc7f0` | selection, Incarnon |
| green, red, amber | `#7edb6a`, `#ff7a6e`, `#f0b354` | better or match, worse or mismatch, warning |

**Type:** Roboto Condensed for titles, tabs, buttons and cards, because it is close to the lettering on the game's cards; Inter with tabular
figures for everything else. Both have the SIL Open Font License and ship with the app.

**Shapes:** square corners, thin lines, no drop shadows on panels. Ornament belongs to the cards only.

- **Results:** the strip holds the headline. The attack cards, charts, layer tabs and timeline of `frontend.md` open below the
  strip as a full-width Results view that replaces slots and collection; the strip stays.
- **Optimizer:** the same slot grid with a lock on each slot, settings on the left where the stats were, progress and best builds on the
  right. Results are shown as rows of small wide cards, so two builds can be compared by eye.
- **Mod, arcane and enemy pickers:** the collection's search, category and sort bar in the same order everywhere.
- **Data and About pages:** plain panels and tables in the same colours, no card art.
- **Behaviour panel:** plain panel, amber mark only on rows that need a look.

---

## 6. Narrow screens

- **900 to 1279 px:** left column and slots side by side; target and selected mod move below them; then the collection.
- **Below 900 px:** one column and a tab bar at the bottom: Loadout, Results, Target. A short strip with damage per second, change and time
  to kill stays at the top in every tab.
  - Slots are two per row and keep their numbers, since position no longer shows the order. Exilus and arcane share the first row.
  - The target is one line in the Loadout tab. The selected mod opens as a sheet from the bottom (not in the mockup).
  - Dragging across a long page is awkward on a phone, so tapping a slot and then a mod is the main way.

---

## 7. Art

### 7.1 Where it comes from (tried on 2026-12-28)

| Source | Result |
|---|---|
| Public Export, `https://content.warframe.com/PublicExport<textureLocation>` | **Works. Main source for pictures.** All 30 sample mods, one weapon and one arcane were fetched. Mod pictures are JPEG, 256 × 256; weapon and arcane PNG, 512 × 512. Example: `https://content.warframe.com/PublicExport/Lotus/Interface/Cards/Images/Rifle/RifleDamageAmountMod.jpg!00_LB-rq5f9lY6XmLf0UNvZUg`. The part from `!` on is required and comes from `ExportManifest.json` |
| Frames in the Public Export | None found in `ExportManifest.json` |
| Wiki image files, `https://wiki.warframe.com/images/<File>` | **Works. Source for frames, pips and symbols.** Example: `https://wiki.warframe.com/images/GoldFrameTop.png`. The list is on `https://wiki.warframe.com/w/Mod/Assets`, which says the parts come from the Warframe Companion app or the Arsenal Twitch extension. Finished cards exist too (`SerrationMod.png`) but have their text baked in |
| WFCD image host `cdn.warframestat.us` | Refused by this environment's network settings |
| WFCD images in its GitHub repository, `https://raw.githubusercontent.com/WFCD/warframe-items/master/data/img/<imageName>` | Works for the one file tried (`SerratedRush.jpg`, 256 × 256). Possible fallback for pictures |

### 7.2 Fetching and caching

- The data build reads each item's `textureLocation` and downloads its picture into the local data directory. The frame parts, pips and symbols are
  a fixed list of about 60 wiki files, fetched the same way, politely and once.
- Cache by `textureLocation`: its hash changes when the picture changes, so a file never needs a second download.
- **Never committed, never in a release file.** The repository is public. Each user's own copy of the app downloads the art.
  `research/external/` is ignored by git; the sample of the mockup lies there in `cache/art/`.
- The app must work without art (section 3). Tests and visual baselines use the drawn card, so no baseline image contains game art.
- Two points for the pipeline and server tickets: `server-api.md` section 10 downloads each image on first use, while the decision above downloads
  at data-build time; and it stores every image as `.png`, while mod pictures are JPEG.

### 7.3 Digital Extremes' terms

The company's own sites are not reachable from here. The wiki page `https://wiki.warframe.com/w/Content_Policy` reproduces the "WARFRAME Content
Policy" (last updated 16 July 2020, retrieved by the wiki on 22 February 2022, original at `https://www.warframe.com/contentpolicy`). Whether it is
still current has not been checked. It asks for:

- **no commercial use:** "Use of Warframe assets must be non-commercial. … Do not charge users to access or own your Warframe creations";
- advertising only if passive, and sponsors only at "a reasonable, minimal level" and clearly not associated with Warframe;
- **no logos:** "Do not use Warframe or Digital Extremes logos without express written consent from Digital Extremes";
- no fan works of others without permission;
- nothing that violates the Terms of Use (`https://www.warframe.com/terms`, not reachable, not read).

The quoted text names no required attribution or notice. We add one by choice, in the footer and on the About page: "Unofficial fan project, not
affiliated with Digital Extremes. Warframe and its artwork belong to Digital Extremes."

For us this means: the app stays free, it uses no Warframe logo or lotus emblem as its own mark, and the name and icon are ours. The policy
does not mention redistributing art files in a repository; not committing them avoids the question.

The wiki's text licence does not cover the art: "The license of wiki-contributed content does not grant rights to third-party intellectual property"
(`https://wiki.warframe.com/w/WARFRAME_Wiki:Licensing`).

---

## 8. What changes in `frontend.md` (not applied)

| Section | Change |
|---|---|
| 1 Stack | Fonts: Roboto Condensed is added; JetBrains Mono is dropped, Inter's tabular figures replace it |
| 2 Project layout | `loadout/`: `ModTile` becomes `ModCard` (wide, full); new `ModCollection`, `SelectedModPanel`, `ConfigTabs`, `ElementLine`, `BehaviourPanel`; `ModPickerSheet` goes. `results/`: new `ResultsStrip`. `design/`: card frames and the drawn fallback |
| 3 Page layout | The three panes (loadout, results, target) are replaced by section 2 here. Results become a strip plus a full-width view. "No page scrolling at 1440 × 900" no longer holds: the collection scrolls under the slots, and the strip stays |
| 4 Component tree | Follows sections 2 and 3 of `frontend.md` as changed |
| 5 State | Configs A, B, C: the document holds up to three mod sets that share polarities. This also affects the build code and the domain model |
| 7 Beyond parity | Add the damage change per collection card |
| 10 Visual design | "Instrument panel" becomes this document; the dark tokens are replaced; "No DE artwork" is replaced by section 7 here; the logo ban stays. The light theme needs its own pass |
| 11 Accessibility | Unchanged. Text over art must meet the contrast target on the brightest picture, which needs a test |
| 12 Budgets | Add image loading: about 1,600 mods, so cards outside the view load late |

Other documents touched if this is accepted: `docs/data/pipeline.md` section 10 (images), `server-api.md` section 10 (frame parts, JPEG, build-time
download) and the candidates endpoint, `domain-model.md` (configs).

---

## 9. Open questions for the owner

1. Is this the look you had in mind?
2. The game's original frames, as in the mockup, or simpler frames of our own around the game's pictures?
3. Do you want Config A, B and C as in the game, or one build plus the pinned one for comparison?
4. Capacity: the game shows what is left. The mockup shows "0 left" large and "60 of 60 used" small. Keep both?
5. Damage change on every card in the collection: useful, or too much?
6. Is the exilus slot of a primary weapon at the top in your game, or on the right?
7. Is a light theme still wanted? The game's look is dark, and a light version would need separate design work.
