# Final-era main story: evidence and local mapping workflow

**Scope:** 2017-08-31 Japanese client v1.239.0.1. This is the source-evidence index for story work; [PRD](../PRD.md) alone sets implementation order, [DESIGN](../DESIGN.md) defines architecture, [PROGRESS](../PROGRESS.md) reports observed playability, and [LORE](LORE.md) describes canon. A main-story ending comes before the custom persistent four-person party. Temporary story-specific allies are allowed when required by actual story scenes.

## Source inventory (2027-01-02)

The final campaign is four major arcs and seven main navigation stages, with twelve earlier Amis tutorial lessons. World in Motion 2 has three alternative paths followed by a common route; Beyond the Truth has a later separate three-way collection choice. Three branches are not three alternate endings. Older SAGA release numbers are not the final player campaign order. The two 2017 finale segments also have essential progression gates, notably the divine weapon quest. See the [official 2014 tutorial announcement](https://document.4gamer.net/games/020/G002086/20140716083/), [2016 rework](https://www.4gamer.net/games/020/G002086/20160623026/) and [2017 finale](https://prtimes.jp/main/html/rd/p/000000035.000025063.html).

A measured audit of 29 individual [Japanese event-log pages](https://eco.lycolia.info/wiki/?Event/Log), not merely the story overview, produced the following source counts:

| Scope | Pages | Objective-like headings | Scene/location sections | Subscene/variant sections | Labeled dialogue turns |
|---|---:|---:|---:|---:|---:|
| Main campaign, all routes | 10 | 150 | 279 | 98 | 6,015 |
| Tutorial (including character introduction) | 12 | 71 | 95 | 18 | 1,390 |
| Level-110/120 weapon event logs | 2 | 23 | 29 | 0 | 180 |
| **Core corpus** | **24** | **244** | **403** | **116** | **7,585** |
| Related bonus lore (not part of core subtotal) | 5 | 21 | 60 | 2 | 304 |
| **All investigated pages** | **29** | **265** | **463** | **118** | **7,889** |

Counts are archival evidence, not official runtime entities or mandatory checkpoints. Method: after page title/cross-reference sections and before comments, count parenthesized top-level objective-style headings, location/scene headings, and nested subscene headings. Dialogue counts reflect explicit bracketed speaker labels in definition lists or preformatted lines; archive variants and formatting can inflate or omit turns. In the main logs, 254 raw distinct speaker labels and 135 normalized distinct scene labels include aliases, groups, voices, repeated or conditional locations; actual actor/map IDs remain unmapped. The [Story Field guide](https://eco.akexorcist.dev/story-field.html) documents **15** primary named story encounters (five, four, two and four across the four arcs); this is not a total boss/fight count, and the mushroom encounter belongs to a specific branch. Original late-game weapon/rebirth paths add fights. An estimated single traversal through both main three-way choices references roughly 124–132 objective-like headings, before classifying required/optional and repeat/resume variants; it is not an official exact count.

### Main story measured per segment

| Segment | Objectives | Scenes | Variants | Turns | Source |
|---|---:|---:|---:|---:|---|
| The Path We Walk | 10 | 40 | 0 | 352 | [MainStory01](https://eco.lycolia.info/wiki/?Event/Log/MainStory01) |
| World in Motion 1 | 11 | 13 | 10 | 176 | [MainStory02](https://eco.lycolia.info/wiki/?Event/Log/MainStory02) |
| World in Motion 2: Emil/Rlyeh | 6 | 7 | 7 | 55 | [MainStory03-1](https://eco.lycolia.info/wiki/?Event/Log/MainStory03-1) |
| World in Motion 2: Belial | 14 | 14 | 0 | 185 | [MainStory03-2](https://eco.lycolia.info/wiki/?Event/Log/MainStory03-2) |
| World in Motion 2: Marsha | 8 | 8 | 0 | 91 | [MainStory03-3](https://eco.lycolia.info/wiki/?Event/Log/MainStory03-3) |
| World in Motion 2: common | 5 | 10 | 15 | 73 | [MainStory03-4](https://eco.lycolia.info/wiki/?Event/Log/MainStory03-4) |
| World in Motion 3 | 17 | 23 | 29 | 679 | [MainStory04](https://eco.lycolia.info/wiki/?Event/Log/MainStory04) |
| Beyond the Truth | 44 | 84 | 4 | 1,498 | [MainStory05](https://eco.lycolia.info/wiki/?Event/Log/MainStory05) |
| Yellow Ruin Wind | 21 | 49 | 9 | 884 | [MainStory06](https://eco.lycolia.info/wiki/?Event/Log/MainStory06) |
| Connecting Feelings | 14 | 31 | 24 | 2,022 | [MainStory07](https://eco.lycolia.info/wiki/?Event/Log/MainStory07) |
| **Total** | **150** | **279** | **98** | **6,015** | [Event logs](https://eco.lycolia.info/wiki/?Event/Log) |

The Marsha route archive page heading is mislabeled Belial, but the index and its scene content identify Marsha. Treat logs as useful preservation evidence with possible errors/gaps. The English [community story overview](https://eco.akexorcist.dev/story.html) and [tutorial guide](https://eco.akexorcist.dev/quest-tutorial.html) provide corroboration, not original server-side scripts.

### Story Fields

The 15 documented primary captures, in arc order (abbreviated descriptions):

1. Emil's East Dungeon adventure, Undead Castle, Light Tower, Titus rescue, submarine pearl hunt.
2. Stein mushroom defense, Resistance operation, Demuropolis assault, Mother chamber.
3. Travel to Emil Dragon, Whale threat.
4. Hastur confrontation, Titania Dragon training, Morg purification, final battle.

First-field implementation should prove native entry, fixed story actor, objectives/door progression, exit, reward and persisted progress. Later fields use shared mechanics for scripted allies, wave defense, phased bosses, level sync and failure/retry as required, not a configurable persistent party. The original first five fields use sync caps 55/65/75/85/90; the final fields have distinct rebirth-level gates. Confirm conditions from local data before wiring them. Replay/extra high-level fights are separate from the main ending.

## Source index and coverage tracking

[story-source-index.csv](story-source-index.csv) has **852 unique archive section references**: 265 objective-like, 463 scene/location, 118 subscene/variant and six context headings. The core corpus has 767 indexed sections (including four context headings); the five related lore pages have 85. Source references use structural heading anchors because some hand-authored anchors repeat. `source_index_id` is the project's source tracking key, **not** an original game event/quest/map ID or automatically a persistent checkpoint. `parent_source_index_id` represents document nesting, **not** an automatic prerequisite. `chapter`, `scope`, `segment` and `route` describe the archival grouping.

Each row begins `mapping_status=source_indexed_only`, `required_for_solo=unclassified`, and `runtime_status=not_verified`; numeric IDs, prerequisite refs and notes are blank. Keep the raw index as evidence; extend reviewed mappings or keep a local working copy for proprietary data. No original dialogue, client files, private paths, current saves or gameplay traces belong in the committed index.

Use a small set of statuses in subsequent work:

| Evidence stage | Completion condition |
|---|---|
| Source indexed | Archive reference recorded; no implementation claim |
| Canonical mapped | Confirm verified original IDs, source version, actual prerequisite/route, classification (required, optional, variant, context, unresolved) and any adaptation decision |
| Implemented | Required referenced entities/actions resolve and the graph has valid transitions |
| Source verified | Fixture/regression scenario demonstrates correct progression, branch, failure, restart and reward safety |
| Native verified | Separate approved real 2017 client test demonstrates required rendered behavior and persisted progress |
| Release ready | Required nodes and chapter boundaries pass, known remaining gaps documented, full applicable CI passes |

Track required unique runtime checkpoints only after classification and deduplication. Do not use the 852 raw references, number of files changed, synthetic test count or translated string count as a player-facing completion percentage. Show current scene/arc, branch coverage, missing evidence and remaining native tests in PROGRESS.

## Local client-data audit: what to map first

The existing [translation inventory](../offline/translations/inventory.json) documents these names in the target client's extracted table archive, without proving schema meanings, live support or row counts. Translation candidate counts are *text cells*, not entities.

| Table(s) | Evidence target |
|---|---|
| `naviinfo.csv`, `naviinfo_category.csv` | Actual navigation entries, prerequisites, objectives/IDs and markers (5,764 / 24 candidate cells) |
| `storyfield_capture.csv`, `storyfield_castinfo.csv`, `storyfield_talk.csv` | Actual capture ID/scene, actor and battle-dialogue references (271 / 438 / 1,520 candidate cells) |
| `storyfield_map_wall.csv`, `sync_data.csv` | Numeric wall/level-sync configurations, even when zero candidate text cells |
| `combat_npc.csv`, `npc.csv`, `npc2.csv`, `npcgrp.csv`, `npc_face_pict.csv` | Exact map-scoped event and actor appearances, dynamic group/portrait mapping |
| `mapname.csv`, `map_info.csv`, `sub_map_tbl.csv`, `autorun_submap.csv` | Map/variant/portal/navigation key candidates; server-side walkability and valid transitions still need independent evidence |
| `monster.csv`, `monstergroup.csv`, `quest.csv`, `item*.csv` | Mob/group, quest objective and item IDs, data types and verified relationships |
| `motion*.csv`, `mission_info.csv`, `mission_instructions.csv`, `status_assign*.csv` | Animation, mission and assigned-stat evidence as needed |
| `unit*`, `partner_*` | Relevant for fixed story ally evidence or deferred party design; do not implement the permanent custom party now |

The [2017 emulator](https://github.com/cm-MMK-2/EcoServerEmulator) primarily declares login/create/move support; the [pinned SagaECO source](https://github.com/tarathep/SagaECO/tree/ab51ddc) contains extensive older NPC behavior but cannot be assumed to cover the 2016–2017 rework. Follow repository license/provenance boundaries. Do not fetch or execute other private-server clients or binaries. The general NPC server dialogue is not proved to be present in the client; `storyfield_talk` is a specific useful candidate, not a guarantee of all dialogue.

### Run a local evidence pass (no client launch)

1. Read [AGENTS](../AGENTS.md#hard-boundaries) and [Windows setup](WINDOWS-DEVELOPMENT.md). Use the user's independently trusted, unmodified reference client (not the patched playable copy), existing toolchain, and existing source archive hash evidence in [source-archives.json](../offline/translations/source-archives.json). Owner approval and Phase 0A security prerequisites remain mandatory where applicable. No client launch, binary modification, firewall/UAC actions, remote downloads or changes in this audit.
2. Reuse [Export-ClientText.rs](../offline/tools/Export-ClientText.rs) per [translation workflow](../offline/translations/README.md). Export table/text into a fresh, git-ignored local folder outside the client and under the approved workspace/temp roots (for example, an unused child of `offline/translations/build/` or the approved local temporary directory). Do not overwrite the source or an existing export; preserve the original archive encoding and data. No raw exports in Git/reports/uploads.
3. Run `python -B offline/tools/Audit-StoryData.py --source <export-root>` over the exported files. It emits metadata JSON to stdout and writes nothing; repeat `--table <allowlisted-table.csv>` for a narrow audit or `--match <exact-cell>` to obtain match counts without echoing the term or source data (arguments may remain in local command history). Default BOM-less decoding is CP932; use `--bomless-encoding utf-8` only with known source evidence. Exit 0 means selected tables parsed, 1 indicates incomplete audit, 2 means invalid/unsafe arguments or root. Inspect actual schema/header and keys locally; compare archive labels against exact local IDs. Numeric or name candidate matches are leads until relationships, map scope, client version and relevant scene evidence are checked. Keep sanitized counts/ambiguities and allowed ID references; never publish raw proprietary rows or dialogue. The attached audit tool is a discovery aid, not an automatic story parser.
4. Map the first real route: Iris/picture-story narrator's dream and weapon/stat allocation → Amis's Flying Garden → Acropolis east bridge → five Crawler hunt/eastern plains → chitin exchange → Downtown/cafe → Amis return. Record map/portal/NPC/event/quest/mob/item IDs, locations, original conditions/rewards and unresolved keys. The first lesson does not use the existing synthetic Pururu/Apple fixture.
5. Map the first real Story Field (Fareast/East Dungeon/Emil): capture ID, map, actor group, quest objectives, supported gates, enemy waves, sync and exit/return. Keep separately proven original data versus inferred/unknown behavior. The actual local archive and live protocol are not available to cloud-only research; report the precise gaps rather than guessing.
6. Report the evidence and propose one small source/native acceptance slice. No native launch or publication automatically follows a read-only audit. Progress toward the story requires phase-specific tests and separate owner approval for actual native tests.

## Phase 1A Local Client-Data Audit Results (2027-01-02)

Performed read-only against the unmodified trusted reference client (`E:\Game\ECO\eco_jp`), with zero client launches, zero gameplay edits, and zero raw exported data committed.

- **Archive integrity (`offline/translations/source-archives.json`):** `4/4` SHA-256 hashes matched exactly (`table.hed`, `table.dat`, `text.hed`, `text.dat`).
- **Export & metadata audit (`Export-ClientText.rs` → git-ignored `offline/translations/build/story-audit-ref-2017` → `Audit-StoryData.py`):** `182` table entries and `1` text entry exported. `Audit-StoryData.py` exited `0` with `audit_complete=True`, **`24/24` allowlisted tables parsed** (`18,838,685` bytes, CP932). Notable row counts (nonblank records): `naviinfo_category.csv` `26`, `naviinfo.csv` `2,008`, `storyfield_capture.csv` `31`, `storyfield_castinfo.csv` `297`, `storyfield_talk.csv` `708`, `storyfield_map_wall.csv` `96`, `sync_data.csv` `46`, `combat_npc.csv` `577`, `npc.csv` `7,700`, `npc2.csv` `3,157`, `npcgrp.csv` `940`, `mapname.csv` `1,478`, `map_info.csv` `381`, `sub_map_tbl.csv` `540`, `autorun_submap.csv` `1,266`, `monster.csv` `5,708`, `quest.csv` `1,357`, `item.csv` `8,908` (plus `item2..7.csv`).
- **34 opening rows mapped in [story-source-index.csv](story-source-index.csv)** (all `runtime_status=not_verified`, remaining `818` rows remain `source_indexed_only`).

### Confirmed vs. ambiguous vs. missing crosswalk

| Opening stage | Evidence status | Verified IDs & locations | Ambiguous / missing gaps |
|---|---|---|---|
| Dream introduction (`Tutorial01:con:001`, `sce:001`, `sub:001..008`) | **Ambiguous** | Maps `30203000`/`30203001`/`30203002` with narrator NPCs `18001632`/`18001633`/`18001634` at `(15,20)` (DEM route is separate: `navi:10201210`, map `30203003`, NPC `11002162`) | Exact race-to-map assignment across `30203000..30203002`; starter weapon grant & stat-allocation script are server-side and absent from `table.hed` |
| Amis's Flying Garden (`Tutorial01:obj:001`, `sce:002`) | **Confirmed (IDs)** | `navi:10201900` (`cat=1 ev=6.1`), map `20081002`, Amis `18001619` `(13,19)`, helm `18001792` `(12,23)`, return marker Uptown `10023000` `(94,135)` | Exact warp/portal trigger coordinates and server-side dialogue lines |
| East Drawbridge (`Tutorial01:obj:002`, `sce:003`) | **Confirmed (IDs)** | `navi:10201910`/`10201920`, Uptown `10023000` `(222,126)` → East Drawbridge `10023100` `(226,127)`, Dark Feather Alma `18001641` (companion `18001642` at `(227,127)`) | Server-side dialogue & cutscene sequencing |
| First Crawler hunt (`Tutorial01:obj:003`, `sce:004..006`) | **Ambiguous** | `navi:10201930`, `quest:10032037` (`type=1`, unlimited time), Eastern Plains `10025000`, Crawler `mob:10050000` (Lv 1, insect) | Chitin item ID ambiguous between `10007500` (`FOOD`) and `10007580` (quest `NONE`); server spawn counts/coordinates, drop rates, and quest reward table missing from client tables |
| Chitin handover (`Tutorial01:obj:004`, `sce:007`, `sub:009..010`) | **Ambiguous** | `navi:10201940`, `quest:10032037`, `10023100` Dark Feather Alma `18001641` `(226,127)` | Exact Chitin ID (`10007500` vs `10007580`) and reward table unconfirmed |
| Downtown & tavern errand (`Tutorial01:obj:005..006`, `sce:008..009`) | **Confirmed / Ambiguous** | `navi:10201950` Downtown `10024000` Alma `18001644` `(182,130)`; `navi:10201960` Alma `18001646` `(208,127)` | Tavern interior map ID ambiguous among `30010000`, `50109000`, `50245000` |
| Return to Amis (`Tutorial01:obj:007`, `sce:010`) | **Confirmed (IDs)** | `navi:10201970` (`done=1`), Uptown `10023000` `(94,135)` → `20081002` Amis `18001619` | Lesson 02 unlock flag and reward grant are server-side |
| Fareast City & Chapter 1 start (`MainStory01:obj:001`, `sce:017`) | **Confirmed (IDs)** | `navi:10011540` (`cat=5 ev=1.1`), Fareast City `10057000`, Emil `11004725` `(250,112)` | Original Lv 50 unlock gate enforced server-side (document any solo adaptation) |
| First Story Field (`MainStory01:obj:002`, `sce:018`) | **Ambiguous** | `navi:10011541`, capture `1000000` (Lv 50–55, 120m, sync `100055`, ally `combat_npc:401` Emil, `3` `castinfo` rows), East Dungeon `120002000` | `storyfield_talk` has `0` rows for `1000000`; exact instance map/wall linkage (`100000000`/`100000010`) and enemy wave scripts are server-side |
| Post-field report (`MainStory01:obj:003`, `sce:019`) | **Confirmed (IDs)** | `navi:10011542` Emil `11004725` at `10057000` `(250,112)` → `navi:10011550` Marsha `11004748` at `10054000` `(158,140)` | Server-side transition flags and dialogue |

**All 15 main Story Field capture IDs confirmed in `storyfield_capture.csv`:** `1000000`–`1000014` (`1000000`–`1000004` Chapter 1, Lv 50–90 sync; `1000005`–`1000008` Chapter 2, Lv 90 sync; `1000009`–`1000010` Chapter 3, Lv 105 sync; `1000011`–`1000014` Chapter 4, rebirthed Lv 65/85/110 sync). Note that `storyfield_map_wall.csv` references `100000000`/`100000010` etc., while `mapname.csv` labels `100000000` differently — treat Story Field instance map IDs as unresolved until runtime evidence confirms them.

**Key missing server-side evidence (not stored in client `table.hed`):** general NPC dialogue scripts, exact portal/warp destination coordinates, monster spawn tables/drop rates, quest reward definitions, exact Dream race-to-map assignment, and Story Field wave scripts.

### Concrete Phase 1B Implementation Plan

1. **Phase 1B-1 — Opening maps, warp seam & Dream Intro (`Tutorial01:con:001`, `sce:001`):**
   - Load required opening map geometry (`30203000`, `20081002`, `10023000`, `10023100`, `10025000`, `10024000`) selectively (no bulk import of all 747 maps).
   - Verify and wire the native map-change warp packet sequence (checklist §1.D) and a minimal SQLite-backed story-node/flag table (atomic, forward-migrated with `VACUUM INTO` backup).
   - Implement Dream narrator scene (`18001632` at `(15,20)` placeholder-labeled until race-to-map confirmed), starter equipment display, and stat-allocation checkpoint → wake in Amis's Flying Garden `20081002`.
2. **Phase 1B-2 — Amis Lesson 01 hunt (`Tutorial01:obj:001..003`):**
   - Wire Amis `18001619` and helm `18001792` on `20081002` → Uptown `10023000` → East Drawbridge `10023100` (`18001641`).
   - Wire `quest:10032037` acceptance, Crawler (`10050000`) spawn/combat on `10025000` (using verified `ActorMob` range `10000..=19999`), 5-kill progression, and Chitin drop (confirm `10007580` quest item vs `10007500` food item before locking reward/handover).
3. **Phase 1B-3 — Handover, Downtown errand & Lesson 01 completion (`Tutorial01:obj:004..007`):**
   - Implement exact-once Chitin handover at `18001641`, Downtown `10024000` (`18001644`/`18001646`) & tavern interior errand (verify `30010000` vs `50109000`/`50245000`), and return to Amis `18001619` unlocking Lesson 02 (`done=1`).
   - Run source tests, loopback tests, and one separately approved native playthrough (relog at checkpoints, failure recovery, duplicate-reward prevention, and optional `10002800` Apple display re-check).

## Effort model (planning only)

The measured source corpus and missing runtime systems suggest roughly 365–760 focused integrated engineering/testing hours for the core campaign with all central narrative branches, assuming the local source crosswalk is useful and only necessary mechanics are restored. This is a broad estimate, not a deadline or a count of human/AI compute hours. At 20 hours/week it is 18–38 weeks, at 30 hours/week 12–25 weeks. The first genuine opening may be available much earlier (days to two weeks after audit and prerequisites), and should recalibrate the estimate. Exclude broad MMO recreation, all race/job parity, optional lore, custom companion system and full text translation from this estimate. Preserve the plot, important original scenes and ending; simplify grind via documented solo adaptations. Use the PRD milestone acceptance, not this time range, to define done.
