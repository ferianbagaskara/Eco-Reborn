# Eco-Reborn Solo — product requirements

[PROGRESS.md](PROGRESS.md) is the current evidence/status; [DESIGN.md](DESIGN.md) is the technical contract. This is the sole product roadmap for the private solo adaptation; the upstream [restoration plan](offline/docs/RESTORATION-PLAN.md) and [vision](VISION.md) remain historical references.

## Product

Restore the preserved 2017-08-31 Japanese ECO client (v1.239.0.1) as an enjoyable, private, fully offline point-and-click RPG. Use the existing local Rust server, Windows launcher and portable SQLite saves. Preserve verified ECO visual identity, main story, characters and lore; distinguish original canon from adaptation in [LORE.md](docs/LORE.md).

Three tracks run together within each playable slice:

| Track | Requirement |
|---|---|
| A — Original restoration | Reuse verified native events, maps, UI and data-driven mechanics. Grow one connected quest/story sequence at a time. |
| B — English localization | Translate the exact source cells/lines used by the slice, preserve tokens and CP932, verify rendering. No invented canon. |
| C — Single-player improvements | Remove Possession gameplay (keep lore), remove grind/multiplayer gates, preserve fair challenge, complete solo main story first; eventually 1 protagonist + 3 AI companions inspired by FFXV, as the final planned feature phase. |

No proprietary binaries/assets/music redistribution, online accounts, telemetry, network multiplayer, remote runtime services or client binary changes. Security remains fail-closed per [AGENTS.md](AGENTS.md#hard-boundaries). Source-only work is not proof that the actual client works.

## Roadmap and acceptance

Player-facing acceptance requires separate approved real-client evidence. Before setup, native validation is **`[BLOCKED ON PHASE 0A]`** until [checklist §0](docs/PHASE-0A-CHECKLIST.md#0-phase-0a-prerequisites-security--trust-gate) clears; then only the applicable §1 checks are required. A source-tested foundation can be complete without passing that gate; the real-client tasks stay open. Every playable slice is delivered with regression tests and save/reload evidence. Do not skip directly to breadth.

### 0A — Trusted client baseline

Source security hardening, locked builds and mock/fixture tests exist. In checklist §0 order, the owner separately approves each required setup action: establish trusted reference, verify manifest and loopback endpoint, verify isolation, then approve the isolated first run and private baseline trace on native Windows. First-run completion is not a prerequisite for its own approval; capability checks in §1 follow the completed baseline as needed. Review [security instructions](offline/security/README.md) and follow the [checklist](docs/PHASE-0A-CHECKLIST.md). Install English only with separate approval; validate its rollback and display before claiming localization complete. Never bypass this gate.

### 0B — Source-only technical foundations

Complete at source level; see PROGRESS for the boundary. Use the existing 10 Hz map tick path, actor registry, party roster, targeting/threat, snapshot and migration backup facilities. Technical maps 20013003 and 10023000 are not the canonical opening sequence. Remaining live event, movement/warp, inventory and stat rendering checks belong on the 0A checklist and are performed only as needed for the first slice. Generalize existing storage and wire server-facing actions narrowly; no new architecture milestone or bulk map import.

### 1 — Authentic opening and narrow core (current)

**1A — Final-client story inventory:** Use [STORY-INVENTORY.md](docs/STORY-INVENTORY.md) and its [source index](docs/story-source-index.csv) to map the 2017 client tables, archive references and missing data. Read the trusted reference with the existing offline exporter; keep extracted data and reports local. Resolve opening map/NPC/event/quest/monster/item IDs and conditions; do not pretend the technical room or quest 10000001 is canonical.

**1B — Dream and first lesson:** Use [LORE §6](docs/LORE.md#6-opening-story-vertical-slice-anchor-phase-1) to restore the dream introduction, Amis's school and Dark Feather's hunt/errand in small connected releases. Implement only required native map changes, equipment/stat progression, combat, inventory, item handover, NPC event state and safe persistence. Add a small reusable story runner through the first observed scene, not a speculative whole-game script converter. Keep source-backed English distinct from adaptation.

**Player acceptance:** From a fresh normal-race character: dream/gear/stat allocation → Amis → verified hunt → quest reward and item handover exactly once → Downtown/cafe sequence → return to Amis → next lesson unlocked → relog with saved state intact. Include death/failure recovery, no stuck dialogue, and no duplicate rewards. Separate release slices are acceptable; no custom companion requirement. Source evidence and approved native client play are both required.

### 2 — Complete the Amis tutorial

Restore the twelve lessons, including the first one from Phase 1. Implement needed mechanics in sequence: normal race/job progression, item use, shops, navigation, small instances, transport and story-specific tutorial interactions. Translate the required text. Keep the original story events, replace repetitive or multiplayer-only practice with explicitly documented solo alternatives, and handle graduation prerequisites deliberately. Start with one normal-race/job route; track other original character variants separately. Retain fixed story NPCs/temporary allies if necessary, not a permanent companion system.

**Acceptance:** A fresh normal-race route can graduate without an MMO grind wall, progress survives relog, and the real Fareast main-story beginning unlocks. Each lesson and necessary prerequisite is covered by source/native evidence.

### 3 — The Path We Walk (main chapter 1)

Restore the final-era Fareast-to-Sky-Tower narrative, including its five documented Story Fields. Implement the native capture/instance seam on the first field; add only evidence-backed enemy waves, simple scripted story allies, objective gates, dialogue, level sync, map return, retry and rewards needed by the next field. Expand skills, items and shops only as needed.

**Acceptance:** The chapter is playable in sequence with English source-anchored content, recoverable death/retry, and verified next-world transition. Instance completion and rewards persist once.

### 4 — World in Motion (main chapter 2)

Restore the Dominion Resistance storyline, its three alternate routes and shared convergence, and four documented Story Fields. Use persistent branch flags and shared encounter mechanisms. Restore the NPC groups, defense, scripted combat, inter-world travel and Mother encounter as required. Prove one route first, then test the other two and convergence before calling the chapter complete.

**Acceptance:** Every supported route is reachable and rejoins correctly, objectives cannot be skipped or rewarded twice, and the Titania phase unlocks. No permanent AI party needed.

### 5 — Beyond the Truth (main chapter 3)

Restore Titania, flying-castle and Tita events, the three alternative collection routes, and Whale Rock, including two documented Story Fields. Preserve meaningful story/item dependencies, but simplify grind rather than reimplement every live-service gate. Keep narrative-specific ally/cutscene behavior bounded to the scene.

**Acceptance:** All central branches converge, Tita and Emil's story events resolve, and the final arc's prerequisites are reachable on the solo route.

### 6 — Final Battle (main chapter 4) and essential progression gates

Restore Yellow Ruin Wind, necessary rebirth/level/job gates before they arise, the story-relevant divine weapon path between finale segments, and Connecting Feelings. Implement required skills, bosses, special effects and four documented Story Fields. Preserve important weapon/dragon trials and plot scenes; make repetitive multiplayer requirements, annual-series prerequisite chains and farming material gates deterministic solo alternatives only when needed and document each adaptation. Do not shortcut via debug cheats. The first complete campaign supports a proven normal-race/job route and all central story branches; remaining original race/job variants (especially DEM's different progression) require their own evidence before claiming full parity.

**Acceptance:** Completing the main story gives a reachable original ending, coherent progression and persistent completion state, no unclassified required blockers, no mandatory custom party, and a safe restart/retry path. All central branches are verified, while optional lore/variants remain clearly classified.

### 7 — Complete main-story QA and release

Run a new-character end-to-end playthrough through the ending; test supported choices/routes, relog at chapter boundaries, failed encounters, save rollback/migration, accurate reward accounting, original visual flow and English rendering. Measure progress against mapped required nodes with native evidence; published source tests alone are not a completion percentage. Close required gaps, record deliberate adaptations and optional/unsupported content explicitly.

**Acceptance:** A stable, private offline main campaign with original narrative and ending, no stuck event/map/character, no network dependency or grind wall. See source and native evidence in PROGRESS and the checklist.

### 8 — Custom four-person AI party (last planned feature phase)

Only **after Phase 7**, investigate restoring the original 2016 Unit System as the native mechanism if compatible with the final client; reuse the existing ActorRegistry/PartyState. Prototype a persistent leader + companions, then four-person following/assist/heal, map/relog sync, native HUD, downed/revive, skills/roles/gear and optional lore-safe banter. Balance a verified campaign around that option rather than making the campaign depend on custom allies.

**Acceptance:** The user can choose the party experience without breaking the completed solo story or invalidating saves. Native rendering/HUD, combat, following, warps/relog and recovery pass independently.

### Optional backlog (outside the current main-story roadmap)

Bonus narrative arcs, remaining race/job coverage, nonessential maps/dungeons, high-level repeat battles, full personal flying gardens/castles, crafting, partner collection, housing, fishing, cards, cash shop and other MMO systems are deferred unless a verified main-story dependency requires a bounded implementation. Do not automatically schedule these after the final planned party phase. Multiplayer and online services are out of scope.

## Solo balance targets

Initial candidates (not implemented defaults): EXP ×3, drops ×2, gold ×2, quest rewards ×2. Tune against actual solo encounter and campaign data; revisit party balance only in Phase 8; keep configurable rates in one future file, do not extrapolate from fixtures. Disable progression cheats in ordinary play; `/godmode`, `/killall`, `/freebies` are development-only. Story progression must never require Possession, another human or an online service.
