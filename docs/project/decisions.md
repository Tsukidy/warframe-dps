Status: living (project management; last updated 2026-12-29)

# Decisions of the owner

What the owner decided about the product, the sources and the scope: one line each, with its date. The questions, the owner's own words and the
manager's rulings are in [`manager-log.md`](manager-log.md); the words of the first request and of the requests of 2026-12-28 in
[`continuation.md`](continuation.md) section 1.

Until 2026-12-28 these decisions stood in `CLAUDE.md`. Documents and code comments that cite "CLAUDE.md" for a decision or a source rule mean this file.

## 1. Product

| Date | Decision |
|---|---|
| 2026-11 | The goal is damage numbers as close to the game as research allows. |
| 2026-11 | Delivery is a local web app: one Rust binary (Axum) serves the API and the built frontend on localhost and opens the browser. No Tauri. |
| 2026-11 | The language is English only, but every UI string goes through an i18n layer, so that languages can be added later as data. |
| 2026-11 | The optimizer runs locally in Rust, may take a while, and uses all CPU cores. |
| 2026-12-28 | Effects that apply differently per weapon (such as Condition Overload or Primary Compression) get behaviour settings per attack. They are resolved automatically where possible, and the user can override them in the UI. Design: [`10-behaviour-profiles-and-overrides.md`](../mechanics/10-behaviour-profiles-and-overrides.md). |
| 2026-12-28 | The interface is our own; the owner will adjust it. The site warframe-damage.com ("the inspiration") was the starting point, not a standard. |
| 2026-12-28 | The interface is modelled on a modern version of Warframe's in-game mod screen. Direction: [`ui-direction.md`](../architecture/ui-direction.md). |
| 2026-12-29 | The mockup is approved: "The mockup looks great I'm happy with it." The game's card frames stay as shown there. |
| 2026-12-29 | Small cards: "the text on the cards when they're in this small form needs adjusted for better readability. A little too close to the bottom." It moves up (ticket T59). |
| 2026-12-29 | Config A, B and C stay, for comparing builds: "Yes I do like the config options for comparisions." They are real configurations of one weapon in the data model and in the build codes. |
| 2026-12-29 | The exilus slot: "Its to the right on weapons. At the top next to the "aura" mod slot on melee/warframes." |
| 2026-12-29 | Light and dark: "If possible we should support both light and dark." Both are built. |
| 2026-12-29 | The damage change under each card of the collection stays as in the mockup, within the time budget for calculations. The owner was unsure what the question meant and did not object (manager's reading). |
| 2026-12-28 | The game's own mod card art is used. The installed program downloads it on first use, by default (2026-12-29); it is not in the repository and not in the program file. |

| 2026-12-29 | This is a personal project, and licences are no question: "Stop asking about licensing right now. This is a personal project. I dont care." Nothing waits for a licence answer; data made from the wiki is committed to this repository. |
| 2026-12-29 | Finished work is pushed and merged into `main` as it lands: "You should be pushing and merging to main as we go." |
| 2026-12-29 | Four choices about the app take their recommended defaults; the owner can change them later. The app remembers behaviour changes per weapon and shows them as "changed by you" (OD-3). A guess is marked only if the other value changes the DPS by at least 1 % (OD-4). There is no single switch that treats all known bugs as fixed (OD-5). Ability Strength follows the equipped mods by default (OD-6). |
| 2026-12-29 | Energy, shields or gauge of an exalted or ability weapon count as its magazine: "Do we calculate the total damage done in a magazine? if we do then we should do the same for it and leave it at that. If not then I dont think we need to adjust anything for it. It doesnt act like a normal reload and I think most people understand there is a limited ammo on incarnon modes." The spec does give damage per magazine (`00` §4.5, `08` §8.5), so the app shows the total damage from one full pool beside it, and for an Incarnon form the damage of one full charge. Damage per second stays "while active": no energy income, no downtime, no uptime model (tickets SPEC-23, T72, T74). |
| 2026-12-29 | Warframes: "We are already doing weapons. Would it really be that hard to implement warframes as well?" The manager told the owner that it will be added. The app works out the stats of the warframe that weapon rules read (Strength, Efficiency, Duration, Range, energy, shields, health, armor, sprint and casting speed) from its mods, arcanes, shards, auras and buffs. A value the user types replaces the derived one. The size of an energy or shield pool, in the row above, comes from these stats too (tickets SPEC-13e, SPEC-25, T75, T76). The damage an ability deals by itself is not part of this (section 3). |

Nothing about the product waits for the owner. The log has the questions and his words.

## 2. Sources of truth

| Date | Decision |
|---|---|
| 2026-11 | Game data is built from open sources: WFCD warframe-items, the DE Public Export and the data modules of wiki.warframe.com. No other calculator is a data source. |
| 2026-12-28 | The inspiration is no source and no reference (ruling R-E). Agreeing with it proves nothing, and disagreeing is no defect. `research/findings/inspiration-*.md` are background. |
| 2026-12-28 | The wiki has the final say on every game rule and number (ruling R-F). |
| 2026-12-28 | Recent tested data in a reputable spreadsheet is relied on until proven false (ruling R-G, given after R-F and adding to it). |

The rest of this section is the source order in full. It binds everyone who writes or changes a game rule or a number. It stands here until
ticket SPEC-00 writes it into `docs/mechanics/00-overview.md` section 1.4; until then it replaces the order given there.

### 2.1 R-F, the wiki

The owner: "The Wiki has final say on everything. It is almost always very up to date. Also including the most indepth correct information.
The Wiki is the 'golden truth'".

How a conflict inside the wiki is read:

- (a) a row for the specific attack beats an entry for the whole weapon;
- (b) an entry for the weapon beats general prose such as "most" or "tend to";
- (c) between two wiki statements on the same point the more recently maintained one wins, so a current page beats an old patch note;
- (d) only if that still leaves a conflict, or the wiki is silent, is the value uncertain: it keeps a default, is flagged in the UI, and may
  go on the in-game test list.

### 2.2 R-G, tested data in spreadsheets

The owner, after he allowed access to the spreadsheets the wiki cites: "If there is a known spreadsheet with up to date tested data we should rely
on the more recent data finding until proven false." and "So long as it seems reputable."

- Tested data with a date beats an undated or untested entry, wherever it sits: a spreadsheet reading (expected and observed damage) outranks a
  wiki entry that is only a tick, a filled-in word or a copied label.
- Between two tested results the more recent decides; a wiki statement whose edit says it was tested and which is newer than the reading wins.
- It holds until proven false by a later test on the wiki, in a sheet or in the game.
- Where there is no newer tested data, the wiki decides as in R-F.
- A sheet is reputable when the wiki cites it for that table, it records how results were obtained, it is maintained, and it agrees with
  itself and the others.

| Sheet | Verdict |
|---|---|
| The two sheets of Prof_Blocks_007 | Reputable tested data, of its age: readings of Update 31.1.0 (February 2022) and of April 2023 |
| The WFCD list, maintained to Update 43 to 45 | Reputable for its first-hand verdicts and for the rows ticked "retested", which count as tested without numbers. Rows marked second-hand, "courtesy of", untested or not owned are supporting evidence only |
| Rainy's list | Superseded by the WFCD list; supporting evidence only |
| The 2022 list | History only |

### 2.3 The order, in short

1. a tested result for the attack, with its date: numbers on the wiki, a reading or a first-hand verdict in a reputable sheet; the most recent wins;
2. the wiki without a test, read by (a) to (c): the attack, then the weapon, then the general rule;
3. an in-game test of our own, for what 1 and 2 leave open. It also replaces an older sheet result; one that contradicts the wiki goes to the
   owner first;
4. our own inference, flagged.

Where a weapon page and the wiki's data module give different numbers, the page value is the default and is flagged. This is the recommended reading,
in force since 2026-12-29; the owner can change it later.

### 2.4 How evidence is written down

- Keep the kind of evidence, and the date of a test, beside each value. The kinds are defined in document 10 §3.2.
- Record both sides of a contradiction in the `docs/mechanics/` file concerned.
- Never override a wiki entry because its evidence looks weak. Only a tested result does that.
- In-game tests are for what 2.3 leaves open; nothing waits for them.

### 2.5 Fresh wiki edits by one unregistered account (caution of 2026-12-29)

One unregistered wiki account changed 29 pages in about an hour in the night of 28 to 29 December 2026, many of them on exactly our open points, and edited the data modules on 26 and 27 December. The account's name and the
questions that rest on its edits are in `research/findings/round3-open-questions-00-03.md` §1. If the editor works from this project's own notes, these edits are our reasoning and no independent evidence. The owner has
answered on 2026-12-30: "No i don't know wiki editors personally." So the editor is a stranger and the edits are independent. He added: "Probably because the game just had a major update and has had major changes happen". Update 45 shipped on 2026-12-09, so a burst of edits on the points it changed is ordinary wiki upkeep, not a reason to distrust the editor. The check below stays only because pages edited in a hurry after an update are the ones most likely to be corrected again soon.

What follows:

- such edits stand like any other, by 2.1 and 2.3;
- because so many pages changed in one burst, an answer that rests only on them stays flagged, and the page and its history are opened again when the spec is written, to see that the edit was not reverted. The tickets that carry the third research round into the spec have this as a step;
- the largest known case is ruling R-H (a) in the register, section 5 (extra tick of Electricity and Gas).

## 3. Scope

| Date | Decision |
|---|---|
| 2026-11 | Server-only features of the inspiration (monthly top-20 usage chart, donations, Telegram) are out of scope. |
| 2026-12-28 | Parity with the inspiration is out of scope: no compatibility mode, no comparison with its results, no import of its links. What matters is that our calculations are correct. |
| 2026-12-29 | Nothing that changes weapon damage is out of scope: "Those need resolved now they're not optional. We are building a comprehensive DPS analysis tool." This adds operator amps, archmelee, Necramech weapons with their exalted weapons, flat damage added after the base mods, damage to several targets, and the other bonuses that the spec had left out. One target stays the default view. Since the end of the third research round it also covers the claws of beast companions, the damage of exalted and ability weapons from one full pool of energy, shields or gauge (section 1), and enemy parts and phases that change the damage taken (manager's application). |
| 2026-12-29 | Still out, because it is not damage of the player's weapons or not the game we model: damage an ability deals by itself; what a companion deals without its weapon or its claws; specters with weapons of their own; the Railjack's own weapons; Conclave; damage the player takes (list of the manager, `ticket-plan.md` §11). |
| 2026-12-29 | The optimizer waits until the calculations are finished: "Put that on the backburner so we stop thinking about it and wasting effort." Its tickets carry the label `deferred`. |
| 2026-12-29 | For the optimizer, later: a good algorithm has to be found first; "the most important thing for the optimizer is DPS", and it must take into account Viral and Corrosive armor strip that a build lacks. A build without them is scored with what that costs (ticket RES-7). |
| 2026-12-29 | How the optimizer may search: "we should have an option for DPS/Single Shot Damage. And do calculations to find the best mod setup for that weapon based on that. We can easily cut down on the amount of mods required to look through. By how additive and multiplicative multipliers interact. Meaning you want good base numbers then to add multipliers on top of eachother." These are guidelines: "Those are not requirements. Guidelines. The goal is to make it efficient. If testing shows a better way of doing that I am okay with it. My goal is a proper working program." |
