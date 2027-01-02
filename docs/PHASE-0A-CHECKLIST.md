# Real-Client Validation Checklist

> **Status:** **§0 is complete** on `main` (`8b894d3`, 2027-01-02) for the preserved 2017-08-31 Japanese client (`eco.exe` v1.239.0.1). §1 records per-capability native checks as individually approved. Existing server wire packet bytes **must remain unchanged** until the relevant behavior has verified evidence via `offline/tools/debug/eco_debug.py trace`.

---

## 0. Phase 0A Prerequisites (Security & Trust Gate)

Follow this sequence, with the separate approvals listed in [AGENTS.md](../AGENTS.md#hard-boundaries). Establish trust, generate the explicitly approved manifest, verify the playable copy and single loopback endpoint, then approve repair and verify effective firewall isolation. These preparatory steps are allowed while Phase 0A is pending only within their authorized scope. Once those prerequisites pass, ask for approval of the isolated first run (including opt-in trace); perform it as standard user and record the baseline. Do not require the first run to be completed before asking to perform that first run. A failed prerequisite stops the sequence. §0, including the first run and baseline opcode report, must pass before §1 gameplay/capability checks. Installing English remains separately approved after this baseline.

- [x] **Trusted reference copy confirmed** outside `E:\Game\ECO\Eco-Reborn\eco_jp`: `E:\Game\ECO\eco_jp` (owner provenance and trust acknowledged honestly; signatures checked on `eco.exe`/`eco_launch.exe` and unsigned files noted — not a malware/authenticity guarantee).
- [x] **Local client integrity manifest generated** via `offline/tools/New-ClientIntegrityManifest.ps1 -AcknowledgeTrustedSource` (`offline/security/client-integrity.local.json`, git-ignored, 5 executable/script entries).
- [x] **Playable client verified** with `Assert-OfflineClientIntegrity -ClientRoot (Join-Path $PWD 'eco_jp')` (`PLAYABLE_CLIENT_INTEGRITY_OK`).
- [x] **`eco_jp/server.lst` verified** as a single loopback endpoint (`Emil chronicle online,127.0.0.1:17831,`), preserving `server.lst.origin`.
- [x] **Firewall isolation applied & verified** (`Repair Isolation.cmd` once with UAC after PR #4/#5, exit `0`; 6 canonical `ActiveStore` blocking rules, 0 `_Staged`; `offline/Set-RebornIsolation.ps1 Status` exit `0` as standard user; Defender and `Domain`/`Private`/`Public` profiles remain enabled).
- [x] **Isolated first-run baseline completed** via `Eco Reborn.exe` (non-Administrator, 3 sessions in `1280×720` windowed mode; login, char create, map `20013003`, 210 moves, save `(62, 64)`, reload at same spot, re-save `(63, 62)` — all `LAUNCHER_EXIT=0`, `NON_LOOPBACK_TCP=0`, `UDP_COUNT=0`, `REMAINING_PROCS=0`).
- [x] **Baseline opcode report captured** (`eco_debug.py trace --all --summary-only` across 8 local trace files: `login` `C>S 13 / S>C 27`, `map` `C>S 387 / S>C 431`, `world` `C>S 12 / S>C 27`, **`unanswered client opcodes: none`**; `ENABLED` marker removed afterward, raw traces remain local & git-ignored).

---

## 1. Per-Capability Real-Client Verification Checklist

Phase 0B merged source-side foundations; none of these unchecked native gates is closed by its tests. With §0 complete, verify only the capabilities needed by the current playable slice, as separately approved per [AGENTS.md](../AGENTS.md#hard-boundaries).

### A. NPC Dialogue & Events *(Phase 1 integration; 0B source foundations complete)*
- [x] Trigger `0x05e6` on a technical test NPC (e.g., `20013003` `11000153` Masha / `11001738` Rebirth Test) and confirm message box opens, displays text, accepts dismissal, and **returns player control cleanly** (no soft-lock). *(2027-01-02: **Verified live** in isolated standard-user multi-click session after adding `S>C 0x05e7 [event_id, 0]` to clear pending lock `0x902df70` (`0x82730e` → `0x85f2d0`): 9/9 `C>S 0x05e6` clicks (`11000153` Masha → unscripted `13000309`/`11001781` → `11001738` Rebirth Test ×2 → unscripted `11001465`/`11000154` → `11000153` Masha repeat → `11001465` repeat) all replied in `0–1 ms` with the 2017 7-packet sequence (`0x05dc`, `0x05e7 [event_id, 0]`, `0x05e8 [event_id, 0]`, `0x03f7`, `0x03f8`, `0x03fa`, `0x05dd`), `17` `0x11f8` moves, `unanswered client opcodes: none`, `LAUNCHER_EXIT=0`, `NON_LOOPBACK_TCP=0`, `UDP_COUNT=0`, `REMAINING_PROCS=0`, tracing disabled afterward; owner visually confirmed all dialogues appeared legibly, dismissed cleanly, and restored movement with no UI glitches.)*
- [x] Verify multi-page dialogue, `Select` choice menu, and close sequence opcodes (`0x05dc`, `0x05e7`, `0x05e8`, `0x03f7`, `0x03f8`, `0x03fa`, `0x05f6`/`0x05f7`, `0x05dd`). *(2027-01-02: `0x05f6`/`0x05f7` verified live on throwaway save — choice menus rendered cleanly, closed cleanly, restored movement; `selection=1` accept/claim, `selection=2` decline, and window cancel sent `selection=255` (handled safely without mutation). Multi-page dialogue still untested beyond single-line messages.)*

### B. Inventory, Equipment & Gold *(Phase 1 integration; 0B source foundations complete)*
- [ ] Replace empty inventory marker `0x0203` (`[0x02, 0x00]`) with real persisted rows from `Store::character_snapshot` and verify bag/equipment/warehouse rendering. *(2027-01-02: `0x0203` `ItemInfo` + `0x09d4` `ItemAdd` + `0x09cf` `ItemCountUpdate` with 211-byte `ItemData` (`0x87a640`) **verified live** for synthetic loot pickup and relog hydration (`character_synthetic_item`, schema v12). Post-test fix corrected synthetic loot from `10020114` (`初心者用BOX`, `type=USE`) to `10002800` (`Apple`, `type=FOOD`) and moved `identified=1` to `[esi+0x20]` (`0x8ca0ba`/`0x8ce2fe`/`0x7d6fee`) — source-verified; optional focused native re-check for `"Apple"` label pending separate approval. Starter/equipment/warehouse rendering remain open.)*
- [ ] Verify item equip/unequip, move, drop, and use opcodes (`0x09c4` / `0x09e2` / `0x09e7` family) and gold display persist across relog.

### C. Character Stats, Level, Job & EXP *(Phase 1 integration; 0B source foundations complete)*
- [ ] Confirm `0x01ff` Mode2 tail (`Unknown9..13`, anonymous `u8`, `ShowTinyIcon`, `DailyDungeonCleared`, `Unknown_[4]`) matches live client display with no visual glitches.
- [ ] Wire live saved values into `0x13c7` (`0x023a`, `0x0244`, `0x0235`), `0x0212`, `0x0217`, `0x021c`, `0x0221`, and `0x0258`/`0x0259` stat preview; confirm client shows accurate level, job, EXP, HP/MP/SP, and derived stats after relog.

### D. Map Transitions & Movement *(Phase 1 integration; 0B source foundations complete)*
- [ ] Confirm `0x11fe` → `0x1239` speed `420` matches natural client walking speed on both technical test maps (`20013003`, `10023000`).
- [ ] Trace real-client click-to-move paths around corners and obstacles before enabling `sim::validate_swept_move` live (ensure legitimate client pathing is not falsely rejected).
- [ ] Verify full map-change warp packet sequence (depart, load screen, destination spawn, `0x01fd` → `0x11fe`, position saved) before wiring `sim::PortalTable` live.
- [ ] *(Baseline note 2027-01-02: `0x0fa5` `BattleStatus` arrives once before `0x11fe` in both map sessions — logged as `UNKNOWN_OPCODE opcode=0x0fa5` pre-load — before normal `0x0fa6` handling post-load.)*

### E. Combat & Monster Actors *(Phase 1)*
- [x] Verify 2017 client monster appear/disappear/move/animation packet layouts (replacing unverified `world.rs:171` assumption). *(2027-01-02: **Verified live** on `20013003` — `0x1220` mob appear, `0x1225` mob delete, and `0x11f9` actor move with `ActorMob` range `10000..=19999` (`0x8e5020` / `0x8e5416`); owner confirmed Pururu rendered, retaliated, died, and respawned cleanly without crashing.)*
- [ ] Verify player basic attack, skill cast (`0x1387`), damage numbers, monster death, EXP gain, loot drop/pickup (`0x07e4`), player death, and revive at safe/home point. *(2027-01-02: `C>S 0x0f9f` → `S>C 0x0fa1`, retaliation/`0x021c` vitals, death/`0x1225`, EXP/`0x023a`/`0x0235`, drop/pickup/`0x07d5`/`0x07e4`/`0x07df`/`0x09d4` (`ActorItem` range `>= 40000`), relog `0x0203`, respawn/`0x1220`, and quest-on-kill **verified live** across two-pass throwaway test (`174 passed`, clean exits, owner confirmed all checks). `C>S 0x0f96` classified as `CSMG_SKILL_ATTACK_STOP` (`0x81dba0`, 0-byte payload, non-blocking); loot ID corrected to `10002800` (`Apple`) + `[esi+0x20]=1` (source-verified). Skill cast `0x1387` and live player-death/revive remain open.)*

### F. Quest UI & Main-Story Flags *(Phase 1–6)*
- [ ] Verify quest board/window opcodes (`0x1965` / `0x1991` family), quest acceptance, live hunt-count updates, timer display, and reward turn-in UI. *(2027-01-02: `0x1969`/`0x1973`/`0x1987`/`0x198c` + `0x09ec` gold update + `0x01ff` gold sync **visually verified live** across 2-pass throwaway test (`PASS1_LAUNCHER_EXIT=0`, `PASS2_LAUNCHER_EXIT=0`, `unanswered client opcodes: none`, `0x11fe` relog hydration in `1 ms`, `0x198c` + `0x09ec gold=80`, DB `Rewarded`/`80`) — owner confirmed Quest window `0/1` → `1/1` → relog `1/1` → cleared, Item window `0 G → 80 G`, and repeat Masha click prevented duplicate reward. Quest board `0x1964`/`0x1965` and timer display remain untested.)*
- [ ] Map exact final-era opening/quest/event/navigation/monster/item IDs from authorized local tables and preserved source references using [story inventory](STORY-INVENTORY.md) and [LORE §6](LORE.md#6-opening-story-vertical-slice-anchor-phase-1) before authoring source-backed English. Never treat the technical fixture IDs as canon.
- [ ] Verify native Event Navigation objectives/markers and story flags across relog; ordinary quest-window evidence does not prove this.
- [ ] Verify a private Story Field lifecycle (entry, objective, required temporary ally, clear/failure/retry, return, once-only reward and relog) incrementally beginning with the first original field.

### G. Optional Custom Party HUD & AI Companion Actors *(Phase 8: only after complete main story and QA)*
- [ ] Verify native PC/Partner appearance packets for rendering 3 server-controlled AI companions cleanly alongside the protagonist.
- [ ] Verify native ECO party-member HUD packets (name, level, HP/MP/SP bars, status icons, map/position sync, downed state).
- [ ] Verify `/party` macro/chat tactical commands and native party/local chat bubble rendering without stalling or desyncing `eco.exe`.

### H. Possession Refusal & English Localization *(Phase 1–7, as required)*
- [ ] Trigger client Possession UI attempt and confirm server keeps `HyouiTarget = u32::MAX` / `HyouiPart = 255`, refuses cleanly with an English system message, and never locks the client.
- [ ] Install reviewed English UI patch via `offline/tools/Install-English.ps1` (after integrity gate clears), verifying CP932 glyph rendering, font readability, box widths, and backup/rollback integrity. *(2027-01-02: **installed / partial** — `changed_cells=6070, changed_members=4, archive_entries=182`, backup verified at `offline/backups/english-20270102-084113-1b0e779e85284570b225b5f8db1827d6`, reference untouched, post-patch integrity/isolation passed, 6m46s session ran cleanly with `409` moves and slot 0 `(63, 62) → (64, 66)`. Owner reported **many Japanese words remain visible** — consistent with documented limits: `strtable.csv` line 419 boundary, embedded images, `eco.exe` strings, XML tables, and server-side dialogue. Slot-1 creation and reload on the patched client not yet re-tested.)*
