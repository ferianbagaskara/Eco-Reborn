# Eco-Reborn — progress & handoff

Last evidence refresh: 2027-01-02. Source baseline: [main ae9456e](https://github.com/ferianbagaskara/Eco-Reborn/commit/ae9456e) ([PR #2](https://github.com/ferianbagaskara/Eco-Reborn/pull/2), [PR #3](https://github.com/ferianbagaskara/Eco-Reborn/pull/3), [PR #4](https://github.com/ferianbagaskara/Eco-Reborn/pull/4), [PR #5](https://github.com/ferianbagaskara/Eco-Reborn/pull/5), [PR #6](https://github.com/ferianbagaskara/Eco-Reborn/pull/6)).
This file records observed evidence, not anticipated features. Product order lives in [PRD.md](PRD.md).

## Current milestone

| Phase | Status |
|---|---|
| 0A — Security, trust & first-run baseline | **§0 Complete** (verified native Windows baseline); §1 capability checks open per slice |
| 0B — Technical foundations | Complete, source-only; wire/UI validation tracked in §1 |
| 1 — First canonical opening slice | In progress (NPC dialogue live-verified; synthetic test quest slice source-verified, native check pending) |
| 2 — Minimal 4-person AI party | Immediately after Phase 1 |
| 3–4 — Early regions, main story, jobs/skills, party polish | Not started at this scope |
| 5 — Optional systems | Deferred |

## Evidence at this baseline

- **CI & source baseline:** PR #4 (`RemoteSigned`, run `53207573853`), PR #5 (`Enforced`/`ProfileInactive`, run `53222464703`), and PR #6 (2017 NPC dialogue + `0x05e7` lock clear, run `53238723890`) passed all 4 GitHub Actions jobs and merged to `main` (`ae9456e`). Uncommitted Phase 1 synthetic quest + gold sync slice (`store.rs`, `map.rs`, `sim.rs`, `protocol.rs`): `cargo build --locked --release` **PASS** (0 warnings); `Test-Source.py` **167 passed, 0 failed, 10 external-reference tests filtered**; `autotest` `smoke.eco` (13/13), `up-town.eco` (22/22), `commands.eco` (21/21) **PASS**.
- **Native Phase 0A §0 baseline (2027-01-02, Windows standard user):**
  - Trusted reference `E:\Game\ECO\eco_jp` acknowledged honestly; local manifest `offline/security/client-integrity.local.json` created (5 executable/script entries, git-ignored); playable `E:\Game\ECO\Eco-Reborn\eco_jp` passed `Assert-OfflineClientIntegrity` (`PLAYABLE_CLIENT_INTEGRITY_OK`).
  - `eco_jp/server.lst` verified at `127.0.0.1:17831` (`server.lst.origin` preserved).
  - `Repair Isolation.cmd` (UAC) exited `0`, promoted 6 canonical `ActiveStore` blocking rules (`0` `_Staged`), and standard-user `Set-RebornIsolation.ps1 Status` passed (`Complete isolation rule set is active.`); Defender and `Domain`/`Private`/`Public` profiles remain enabled; execution policy scopes remain `Undefined`.
  - 3 isolated standard-user sessions (`1280×720` windowed via local uncommitted `offline/launcher-settings.txt`, `eco.ini` backed up to `offline/backups/eco.ini.bak`): login, character creation, map entry (`20013003`), movement (`210` `0x11f8` moves), save (`(62, 64)`), clean reload at the same spot, and re-save (`(63, 62)`) all exited `0` with `NON_LOOPBACK_TCP=0`, `UDP_COUNT=0`, `REMAINING_PROCS=0`.
  - `eco_debug.py trace --all --summary-only` across 8 local trace files: `login` `C>S 13 / S>C 27` (`keepalive 22`), `map` `C>S 387 / S>C 431`, `world` `C>S 12 / S>C 27`, **`unanswered client opcodes: none`**. Local `ENABLED` marker removed afterward (raw traces remain local & git-ignored).
  - `0x05e6` (`NpcEventStart`): **Verified live** (2027-01-02, isolated standard-user multi-click session on `20013003` after adding `S>C 0x05e7 [event_id, 0]` to clear pending lock `[0x902df70]` at `0x82730e` → `0x85f2d0`): 9/9 `C>S 0x05e6` clicks (`11000153` Masha → unscripted `13000309`/`11001781` → `11001738` Rebirth Test ×2 → unscripted `11001465`/`11000154` → `11000153` Masha repeat → `11001465` repeat) replied in `0–1 ms` with `0x05dc` → `0x05e7 [event_id, 0]` → `0x05e8 [event_id, 0]` → `0x03f7` → `0x03f8` → `0x03fa` → `0x05dd`; `17` `0x11f8` moves; `unanswered client opcodes: none`; `LAUNCHER_EXIT=0`, `NON_LOOPBACK_TCP=0`, `UDP_COUNT=0`, `REMAINING_PROCS=0`; tracing disabled afterward. Owner visually confirmed all dialogues appeared legibly, dismissed cleanly, and restored movement with no UI glitches.
  - `0x05f6`/`0x05f7` (`Select` choice menu): **Verified live** (2027-01-02 throwaway save tests: menus rendered cleanly, closed cleanly, restored movement; `selection=1` accept/claim, `selection=2` decline, and **close/cancel sent `selection=255`** — handled cleanly without mutating state).
  - `0x1969`/`0x1973`/`0x1987`/`0x198c` + `0x09ec` (synthetic quest `10000001` + live gold update): **Visually verified live** (2027-01-02 two-pass throwaway test, `PASS1_LAUNCHER_EXIT=0`, `PASS2_LAUNCHER_EXIT=0`, `unanswered client opcodes: none`, tracing disabled afterward, original `world.sqlite` restored byte-for-byte with SHA-256 verified): Pass 1 persisted `status=2, progress=1, reward_claimed=0` (`gold=[]`); Pass 2 `0x11fe` hydrated `0x1969`/`0x1973 [1,0,0]`/`0x1987 status=2` in `1 ms`, turn-in sent `0x198c` + `0x09ec gold=80`, DB persisted `status=3, progress=1, reward_claimed=1` (`gold=80`). Owner visually confirmed the native Quest window (`0/1` → `1/1` → relog `1/1` → cleared), Item window (`0 G → 80 G`), and repeat Masha click preventing duplicate reward with no choice menu.
- **Open native findings:**
  - `0x0fa5` (`BattleStatus`): arrives once before `0x11fe` (`UNKNOWN_OPCODE opcode=0x0fa5` logged pre-load) before normal `0x0fa6` handling post-load.

| Area | Actual implementation / open boundary |
|---|---|
| Gate/Login/Map, login/slots/create/select, map entry, position and basic movement | **Verified live** on 2017-08-31 JP client (`eco.exe` v1.239.0.1) in `1280×720` windowed mode (`20013003` technical test room only; not a restored opening route). |
| Tick and simulation | `main.rs::serve_with_idle_timeout` advances map ticks during idle/traffic; single accepted connection per role. `protocol.rs::Connection` owns simulation, snapshot, character lifecycle. |
| Actors, party and movement | `sim.rs`: ActorRegistry reserves current player ID, TargetRef, ThreatTable, PartyState capacity 4, tick accumulator, PortalTable and swept movement helpers. Portal and swept checks **not** wired into live packet path; no active companion AI. |
| Save safety | `store.rs::Store::open` creates v11 SQLite save (v10 live save `world.sqlite` migrates safely with WAL-safe `VACUUM INTO` backup `save.db.v10.bak`). `character_snapshot` reads existing data into map session; `character_synthetic_quest` persists synthetic test quest acceptance, progress, and exactly-once gold reward (`<= 99,999,999`). |
| Quest, monster, EXP and reward | Narrow CLI/test primitives in world.rs, quest.rs, quest_rewards.rs, progression.rs, starter_catalog.rs and store.rs. Not a full live encounter or story system. Map-scoped synthetic technical-test NPC dialogue (`11000153` Masha, `11001738` Rebirth Test on `20013003`, plus `event_unavailable` fallback) is **verified live** on 2017 `eco.exe` v1.239.0.1 (9/9 native multi-click session). One **synthetic technical-test quest** (`10000001` on `20013003`: Masha offer/turn-in choice menu `0x05f6`/`0x05f7` → Rebirth Test objective `1/1` → Quest window `0x1969`/`0x1973`/`0x1987`/`0x198c` + `0x11fe` relog hydration → atomic `+80` gold once + live `0x09ec` / `0x01ff` gold sync) is **source-tested and visually verified live** (`Test-Source.py` **167 passed, 0 failed, 10 external-reference filtered**; `smoke.eco` 13/13, `up-town.eco` 22/22, `commands.eco` 21/21; 2-pass throwaway test). **NOT canonical story content.** |
| English | **Installed / partial** (`Install-English.ps1 -ClientRoot eco_jp`, `changed_cells=6070, changed_members=4, archive_entries=182`; backup verified at `offline/backups/english-20270102-084113-1b0e779e85284570b225b5f8db1827d6`, reference `E:\Game\ECO\eco_jp` untouched; CRLF/LF checkout line-ending note on 33/45 pinned files, 0 content mismatches). 6m46s session ran cleanly (`409` moves, slot 0 `(63, 62) → (64, 66)`, `LAUNCHER_EXIT=0`, `NON_LOOPBACK_TCP=0`, `UDP_COUNT=0`), but owner reported **many Japanese words remain visible** (`strtable.csv` line 419, embedded images, `eco.exe` strings, XML, server dialogue). Slot-1 creation/reload on patched client not re-tested yet. |
| Security | Manifest, isolation, standard-user launcher, `RemoteSigned` startup, `Enforced`+`ProfileInactive` validation, static exit-code reporting, path and privacy checks all **verified live** on Windows. |

## Next slice: review synthetic quest + gold sync PR

1. **PR review & approval:** Publish the reviewed 6-file PR (`PROGRESS.md`, `docs/PHASE-0A-CHECKLIST.md`, `offline/src/store.rs`, `offline/src/map.rs`, `offline/src/sim.rs`, `offline/src/protocol.rs`; excluding local `offline/launcher-settings.txt`) after owner approval.
2. **Next Phase 1 step:** Verify exact 2017 canonical opening route/quest IDs/dialogue (`docs/LORE.md §6`) and the minimal live combat/monster encounter seam (§1.E), or review Track B English UI gaps separately.
3. **Open blockers:** Pre-load `0x0fa5` (`BattleStatus`); native quest board (`0x1964`/`0x1965`) & timer display; exact 2017 canonical opening route/quest IDs/dialogue; Track B English UI gaps.
4. Keep `offline/launcher-settings.txt` (`display = windowed`) local and uncommitted. No bulk map import, no commit/push without approval, and no invented story.

## Update format (one compact entry per integrated slice)

Replace the current milestone/evidence/next-action sections with the latest verified facts and keep a short prior-evidence reference if needed. Avoid a running transcript or per-agent diary.

- **Base / candidate:** commit or tested staged tree, changed files.
- **Outcome:** actual player-visible behavior (or explicitly source-only behavior), track A/B/C.
- **Verification:** command + result, evidence class (source / synthetic loopback / native client), excluded tests and failures.
- **Open:** one blocker or remaining acceptance item, required user approval; **Next:** exact smallest action and expected test.
- Update a product/design document only for a genuine decision; do not duplicate status across docs. No commit/push/PR/merge without owner approval; never include raw local evidence or sensitive data.
