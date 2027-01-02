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

## Effort model (planning only)

The measured source corpus and missing runtime systems suggest roughly 365–760 focused integrated engineering/testing hours for the core campaign with all central narrative branches, assuming the local source crosswalk is useful and only necessary mechanics are restored. This is a broad estimate, not a deadline or a count of human/AI compute hours. At 20 hours/week it is 18–38 weeks, at 30 hours/week 12–25 weeks. The first genuine opening may be available much earlier (days to two weeks after audit and prerequisites), and should recalibrate the estimate. Exclude broad MMO recreation, all race/job parity, optional lore, custom companion system and full text translation from this estimate. Preserve the plot, important original scenes and ending; simplify grind via documented solo adaptations. Use the PRD milestone acceptance, not this time range, to define done.
