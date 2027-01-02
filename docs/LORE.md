# Canonical lore and final-era main story (`docs/LORE.md`)

Use this as the narrative reference, not the implementation status. The product order is [PRD](../PRD.md); measurable source evidence belongs to [STORY-INVENTORY](STORY-INVENTORY.md) and [the source index](story-source-index.csv). Keep original lore, working translations, historical variants and solo adaptations separate. Never resolve uncertain dialogue, event IDs or character details by invention.

## 1. World cosmology and history

The campaign concerns three interconnected worlds: Emil, Dominion and Titania. Acronia and Acropolis are central to the Emil World. The final-era Titania arc describes the worlds as having once been united, the disaster that compelled them to separate, and flying castles used for dimensional escape. The civilizations diverged culturally and technologically. See the [Beyond the Truth event log](https://eco.lycolia.info/wiki/?Event/Log/MainStory05) and [historical chronology transcription](https://ecomm.comyu.org/entry78.html) (a fan transcription of a 2014 developer broadcast, not a standalone official transcript).

The precise connection to Earth, original catastrophe, construction and purpose of each tower, and chronology of ancient civilizations still require cross-checking against scene-specific original evidence. Do not infer that the Titania and Dominion worlds are literally geographic layers above and below Acronia, or that one particular tower caused the entire dimensional collapse.

## 2. Playable races and factions

| Race | Role | Representative story NPCs |
|---|---|---|
| Emil | Human race of the Emil World | Emil, Marsha |
| Titania | Winged race linked to Titania World | Titus, Tita |
| Dominion | Winged race linked to Dominion World | Belial, Rlyeh |
| DEM | Mechanical race; *Deus Ex Machina*; playable race introduced in SAGA 10 | Lux, Lily, Mother |

See [race reference](https://eco.akexorcist.dev/races.html) and [DEM reference](https://eco.lycolia.info/wiki/?DEM). DEM has different character progression and event variants. An ordinary-race path is not proof of DEM support. Verify names, model IDs, character identity and spellings against final-client tables before selecting portraits or dialogue labels.

## 3. Main cast and places

Emil, Marsha, Belial, Rlyeh, Titus, Tita, Lux and Lily are central recurring characters. The main story traverses places including Fareast, Acropolis, Morg, Tonka, Mai Mai, Sky Tower, the Dominion resistance areas, Demuropolis, Titania/El Ciel and Whale Rock. The late story resolves the war, Tita's revival, Emil's memories and the threat posed by Hastur and Cthulhu. The exact scene order and character roles must follow the [final-era event logs](https://eco.lycolia.info/wiki/?Event/Log), not name similarity, test NPCs or a historical plot summary.

Temporary plot-specific allies are part of the original story. That does not require implementing the separate custom FFXV-inspired four-person party before the original ending.

## 4. Possession (憑依) — lore and solo adaptation

Possession is part of original ECO's lore and gameplay history. The private solo project deliberately excludes possession gameplay while retaining supported narrative references and preserving story meaning. The final-era client may mention or test possession during a tutorial or event; adapt only the blocking gameplay requirement and document the difference. Keep native possession fields empty and verify harmless refusal as required by the [checklist](PHASE-0A-CHECKLIST.md); do not claim an untested handler works.

## 5. Final-era campaign versus historical SAGA updates

SAGA 0–18 is a release-era history, not 19 consecutive main-story chapters for a new player on the final JP client. In 2014, the Partner Update changed the opening to a dream/Amis tutorial ([developer preview](https://document.4gamer.net/games/020/G002086/20140716083/)). The 2016–2017 story overhaul added a renewed prologue, Story Fields and supporting systems; later updates reorganized older arcs. Use the following story structure for restoration.

| Campaign sequence | Working English title | Evidence / scope |
|---|---|---|
| Introduction | Dream and Amis's School | Twelve beginner lessons, original tutorial before main-story prologue; [2014 interview](https://game.watch.impress.co.jp/docs/news/657979.html) |
| Chapter 1 | The Path We Walk (君と歩く道) | Fareast and early regional adventures; [2016-06-23 publisher release](https://www.4gamer.net/games/020/G002086/20160623026/) |
| Chapter 2 | World in Motion (動き出す世界 1–3) | Reworked SAGA 8–10 Dominion Resistance events, three World in Motion 2 routes before convergence; [2016-09-29 release](https://www.4gamer.net/games/020/G002086/20160929017/) |
| Chapter 3 | Beyond the Truth (真実の先へ) | Reworked SAGA 11–13 Titania, Tita, Emil and Whale Rock; [2016-12-26 release](https://ddo.4gamer.net/games/020/G002086/20161226011/) |
| Chapter 4A | Yellow Ruin Wind (破滅の黄風) | First part of Hastur finale; [2017-03-23 release](https://www.4gamer.net/games/020/G002086/20170323016/) |
| Essential gate | Divine weapon | Weapon/rebirth and story dependencies; [Lv 120 reference](https://eco.akexorcist.dev/quest-lv120-weapon.html) |
| Chapter 4B | Connecting Feelings (つなぐ想い) | Final confrontation and original main-story ending; [2017-05-25 publisher announcement](https://prtimes.jp/main/html/rd/p/000000035.000025063.html) |

### Historical SAGA timeline (reference only)

This is the update history, not a list of separately required main-story quests. Working titles and historical dates are indexed in the [ECO Archive timeline](https://eco.akexorcist.dev/story.html); the 2014 developer interview describes the later Partner Update as equivalent to SAGA 19 without using that number for its title. For exact plot and gameplay changes, consult the relevant original release and final-era event log rather than assuming continuity from a SAGA name.

| SAGA | Historical update title (working English) | Release era |
|---:|---|---|
| 0 | Rumble of Acronia | 2005 |
| 1 | Northern End and Infinite Corridor | 2005 |
| 2 | The One to Run in the Dawn | 2005 |
| 3 | Land of Harvest and Dark Castle | 2006 |
| 4 | Wind from Rising Nation | 2006 |
| 5 | Island of Creation and Craft | 2006 |
| 6 | Door of Neogenesis | 2007 |
| 7 | Faraway to Waterlayer | 2007 |
| 8 | Song for Battle Field | 2008 |
| 9 | Eternal Paradise | 2008 |
| 10 | False Gods and Machine Memories | 2009 |
| 11 | Time to Rouse | 2010 |
| 12 | Reviving Pulse and Guardian of Heaven | 2010 |
| 13 | Lands for Groundbreaker | 2011 |
| 14 | Deep Green Door | 2011 |
| 15 | Eternal Bond | 2011 |
| 16 | Ice Queen Memories | 2012 |
| 17 | Ancient Seal and Endless Cage | 2012 |
| 18 | Rust on Mirage | 2013 |

The archive groups Deep Green Door, Eternal Bond, Ice Queen Memories and Red Rusted City as related bonus story arcs, not all mandatory steps toward Connecting Feelings. They and the original historical SAGA timeline are preserved in [the story overview](https://eco.akexorcist.dev/story.html). Restore the central story first; do not quietly discard lore or manufacture a prerequisite. The original source index also distinguishes two weapon events and related lore events.

## 6. Opening Story Vertical Slice Anchor (Phase 1)

**Final-era opening evidence:** In the 2014 update the picture-story narrator Iris introduces a new character in a dream; the preserved first tutorial log records ordinary-race variants, starter weapon equipment, experience and stat allocation, and waking to meet Amis. The beginner school sequence then proceeds through Amis's Flying Garden and the first errand. The older Tita/Masha airship and other tutorial generations are not evidence of the final 2017 new-character route.

**First documented lesson:** Talk to Amis, descend to Uptown, find Dark Feather Alma at Acropolis's east bridge, defeat five Crawlers in the eastern plains, provide one chitin, follow the Downtown/cafe sequence and return to Amis. These goals are documented in the [first original tutorial log](https://eco.lycolia.info/wiki/?Event/Log/Tutorial01) and [tutorial guide](https://eco.akexorcist.dev/quest-tutorial.html). This is distinct from the later Fareast main story with Emil and Marsha, which unlocks after the school tutorial (original level-50 gate). No guessed numeric ID or exact reward is implied.

**Implementation boundary:** `20013003` is a technical test room; `10023000` is Acropolis Uptown used in prior source tests, not proof of the correct new-character entry. The synthetic quest `10000001`, Pururu and Apple test exercise are not this narrative. Use the final-client audit to confirm the dream, tutorial, actual map routes and exact event/NPC/quest/monster/item IDs. Until mapped, keep the opening marked unresolved. Split the dream/equipment and real hunt/return into small verified slices if necessary. Restore the actual original progression rather than relabeling a fixture.

## 7. Unresolved details and verification

- Exact IDs, local table columns, spawn coordinates, portal links, unlock flags, reward definitions, story capture IDs, boss behavior and all race/job-specific variations. Inspect authorized final-client resources and preserve reference provenance. A wiki heading/speaker name is not a game ID; an older SagaECO script is not proof of 2017 behavior.
- Exact multi-page dialogue, scene/cutscene sequencing, temporary allies, branches, resume states and special event controls. Use the source index and [story inventory workflow](STORY-INVENTORY.md); leave missing steps explicit instead of reconstructing a supposed original dialogue from memory.
- Actual material/level/rebirth gates and meaningful story elements separate from multiplayer/economy repetition. Record deliberate offline changes as adaptations (see PRD), not original game rules.
- Historical details (ancient chronology, races, dragon identities, lesser events, route-specific lore) need scene-level citations, not assumptions from early editions. Do not copy proprietary scripts, raw archived dialogues or game assets into the public repo.

More exact references and the complete per-segment count methodology are in [STORY-INVENTORY.md](STORY-INVENTORY.md).
