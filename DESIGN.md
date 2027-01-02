# Eco-Reborn Solo — technical design

Use this when changing architecture or persistence. [PRD.md](PRD.md) owns scope and order; [PROGRESS.md](PROGRESS.md) owns what is implemented/tested. Never infer real-client support from a source abstraction.

## Existing runtime, not a replacement engine

```text
Eco Reborn.exe (C# WinForms, single-instance)
  -> Start-EcoReborn.ps1 (normal user; path, integrity, loopback and firewall gates)
       -> eco-reborn.exe serve-world 17831
       -> eco-reborn.exe serve-login 17832
       -> eco-reborn.exe serve-map   17833
          -> shared offline/saves/world.sqlite
       -> eco_jp/eco.exe
       -> optional eco-window.exe
```

All services bind to 127.0.0.1. The original client stays unmodified. See [security policy](SECURITY.md), [client trust](offline/security/README.md) and [approval gate](AGENTS.md#hard-boundaries). Preserve launcher exit-code parity (3 isolation, 4 integrity, 5 elevated), private allowlisted reports and fail-closed path/integrity/firewall checks. Do not expose the services even for testing. Application firewall rules are not a sandbox.

## Simulation and protocol seam

- Reuse `main.rs::serve_with_idle_timeout` (map read timeout bounded by tick interval; elapsed-time stepping both during idle and traffic; finite idle expiry, bounded input). The accept loop remains sequential; no general multiplayer/server rewrite. Do not claim continuous autonomous combat or asynchronous TCP just because ticks exist.
- `protocol.rs::Connection` owns a `sim::Simulation` and character snapshot per connection, initializes them on map entry, synchronizes accepted movement, and resets state when the character/session changes. Keep network framing and accepted packet behavior unchanged until specific evidence warrants a change. See [protocol-evidence](.agents/skills/protocol-evidence/SKILL.md).
- `sim.rs`: 100 ms fixed-timestep accumulator (bounded catch-up), `ActorRegistry` with opaque ActorId distinct from persistent character IDs, reserved current wire player ID, ActorKind/Faction/Vitals, TargetRef, ThreatTable, PartyState (leader + 3 optional slots), PortalTable and swept-move helper. Retain compatible wire IDs; don't invent layouts for companions or new actors.
- `terrain.rs` owns walkability/map data. Only the two technical maps 20013003 and 10023000 are loaded by default. PortalTable/validate_swept_move are source helpers; verify actual route/wire behavior before using them live. Do not import the world to fix one portal.
- Simulation owns combat/actor state. Protocol translates verified requests to domain actions and domain results to confirmed packets. Store owns durable state. For Phase 1 implement only the needed action and output; no speculative feature framework.

## Durable state and migration

- Reuse `store.rs` (schema v12 at the PR #8 baseline, exclusive forward migrations, foreign keys, 5-second busy timeout, integrity/type/ownership/row checks). Unknown versions and corrupt inputs fail closed.
- Existing `backup_before_migration` uses SQLite VACUUM INTO for a self-contained consistent snapshot including committed WAL data, with unique names under `<save-parent>/backups/<save-name>.v<version>.bak`. Preserve this fail-closed path; never copy a live sqlite file by itself. Verify restore, non-overwrite, rollback and path boundary when touching migrations.
- `character_snapshot` reads existing persisted progress/stats/inventory/gold as optional known values; absence is not zero or a permission to fabricate defaults. Live rendering and generalized writes are still incomplete. Reuse current validators and transactions; only add required tables/columns once the slice proves need. Preserve existing rows, legacy unknowns and character ownership.
- Quest lifecycle and reward transactions are deliberately narrow source-tested primitives; extend them to the verified quest only after reviewing their fixture-specific constraints. Ensure flags, reward state, inventory/gold/EXP and relog cannot double-grant or partially apply. Death, logout, failed action and interrupted writes preserve consistent progress.

## Native-client observations and guardrails

Existing code encodes prior interoperability assumptions (map-entry packet tail, occupied-slot semantics, login/selection reply sequence, frame handling). Preserve regression-tested bytes; consult current code/tests rather than maintaining a second packet spec here. These assumptions are not a fresh live validation of Fer's client. The [Phase 0A checklist](docs/PHASE-0A-CHECKLIST.md) specifies required verification of event open/show/close, inventory and stat rendering, speed, warp sequence, combat/quest UI and party HUD.

New wire integration requires role/direction, field evidence and expected client reaction. Unknown fields remain explicitly unverified. No guessed packets, packet-layout copying divorced from client version, or protocol/cryptography redesign. Preserve read limits, loopback binding, owner checks and privacy. Native client operations stay **[BLOCKED ON PHASE 0A]** until security prerequisites clear, and every actual launch remains separately approved.

## Story actions and text (proposed, not yet implemented)

- Read [STORY-INVENTORY.md](docs/STORY-INVENTORY.md) and match the original final-era client tables and archive evidence before mapping a story node. `docs/story-source-index.csv` records archive section references, not executable scripts or original game IDs. A section may be a repeated location, optional branch, dialogue variant or context, not an independently saved checkpoint.
- Use existing `quest.rs`, `quest_rewards.rs`, `progression.rs`, `world.rs`, `starter_catalog.rs`, `content.rs`, `sim.rs` and `store.rs` before adding systems. Technical test quest and mob IDs are fixtures, not canon. Keep the exact selected source references, verified numeric IDs and unresolved mappings separate from project-defined IDs.
- Introduce a small versioned story graph and runner through the first real dream/lesson slice: explicit project node ID, verified original map/NPC/event/quest refs, prerequisites, trigger, actions, choices/conditional branches, next node(s), rewards and source/localization refs. Reject duplicate or dangling IDs, unbounded script steps, unsupported verbs and unreachable required next nodes. No arbitrary code execution or speculative whole C# converter. Extend content/verbs only as new proven scenes need them.
- Separate ordinary quest state (hunt/collect/report/reward), durable narrative flags (chapter/node/branch), and transient scene/capture state. Use the existing SQLite store, ownership, migration and backup guardrails; persist stable progress, claim identity and reward effects in an atomic transaction. On interrupted dialogue/combat or connection reset, restore a safe checkpoint and release locks; never duplicate item/gold/EXP rewards on retry/relog. The scene executor should be independent of serialization; protocol emits verified packets to reflect committed state.
- Native Event Navigation is a distinct story feature, not the standard quest window. Verify its original client data and opcode behavior in the applicable slice. If initially unavailable, an explicit local menu/dialogue fallback is acceptable for bounded testing, not proof of native parity. Candidate table filenames and cell counts are evidence index leads, not verified column schemas.
- English localization uses exact authorized source cells or dialogue references, appropriate source archive checks, CP932 and control-token order; reviewed-batches.json pins included rows. Existing tools build staged tables; install with backup and separate approval only. Use [English localization](.agents/skills/english-localization/SKILL.md). Keep extracted client resources and proprietary full dialogue local; reference metadata and independently written code may be committed subject to [NOTICE](offline/NOTICE).
- Possession is lore, not a mechanic. Preserve empty native possession fields (HyouiTarget = u32::MAX, HyouiPart = 255) and verify a harmless refusal/return-to-control before enabling a relevant interaction. No guessed handler or soft-lock.

## Combat, Story Fields and party evolution

- Phase 1 extends the already verified technical PvE/quest loop only as needed by the authentic opening and first hunt. Generalize fixture-bound item/reward/novice progression limits only after exact requirements and tested safe save migration are known. Use real item IDs, distinct actor ID ranges and validated maps. Server owns targeting, damage, cooldown, recovery and rewards; actual rendered behavior and source fixtures remain separate evidence. Verify map change and equipment/stat updates before calling the dream and tutorial playable.
- From Phase 3, implement an evidence-backed private Story Field lifecycle on the existing simulation: scenario ID/instance context, entrance/return map, fixed story NPC/actor groups, wave/clear/protect/collect conditions, portal/wall/phase gates, duration, optional sync, start/clear/fail/leave/retry and once-only reward. Persist only safe resume points at first, not every animation frame. Clear actors, targeting, drop claims and pending dialogue on leaving, failing, switching or relogging; check ownership on every mutation. Do not implement generic multi-user matchmaking or battle instances unrelated to the current campaign.
- Temporary original story allies are scoped to individual scenes where verified and necessary. Use the existing actor registry and simple follow/assist/protect behavior; no permanent player-customizable party slots, loadout, banter, or companion progression until after the solo ending and Phase 7 QA. Later Phase 8 may investigate the native 2016 Unit System and use the existing four-slot roster if supported; retain the current party-ready abstractions without making them a story dependency.
- Tune skills, levels, jobs, essential weapon/rebirth trials and encounters for one player with story-specific support. Record original rules and explicit solo adaptations separately; avoid repeated MMO gates and keep development-only cheats out of acceptance.

## Verification seam

Use the [regression-testing skill](.agents/skills/regression-testing/SKILL.md) for existing Rust, synthetic loopback, Python and Windows mock entry points. Tests need no proprietary client; native play and screenshots remain separately approved. Choose one integrator for changes that cross simulation, protocol and store, and add focused tests at that seam before running broad checks. No second architecture/framework, unnecessary dependency or CI replacement just to organize the work.
