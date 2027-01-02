---
name: combat-party-balance
description: Use for combat, monster AI, encounter tuning, progression rates or four-person companion behavior.
---

# Balance around playable slices

1. Read current [PROGRESS](../../../PROGRESS.md), [PRD](../../../PRD.md) and the simulation/save sections of [DESIGN](../../../DESIGN.md). Keep Phase 1 to one verified encounter using the existing ActorRegistry, TargetRef, ThreatTable, PartyState and current tick; avoid permanent custom companions before the complete solo ending and campaign QA (PRD Phase 8). Fixed story allies may be added only where the verified scene needs them.
2. Model the smallest action with explicit actor ID, map, valid target/range, cooldown and result. Reuse world/progression/stats/quest rewards and store constraints. Track documented data provenance; unknown formulas or packet layouts stay unverified. Use [protocol-evidence](../protocol-evidence/SKILL.md) for native integration.
3. Test deterministic success/failure, ownership/target validity, death/revive, one-time reward, interrupted state, relog and tick bounds. Compare player time-to-kill, risk, recoverability and reward pacing in the current encounter against the solo goal; rate candidates in PRD are hypotheses, not existing settings. No cheat-assisted acceptance, forced grind or Possession.
4. For each original Story Field, validate the scenario entry/exit, objective conditions, actor lifetimes, fixed story allies, failure/retry and reward state before adding more fields. Only after the full campaign and QA in Phase 7 may Phase 8 investigate the native Unit System and reuse the roster for a customized four-person party.
5. Run the focused simulation/reward/persistence tests, then one applicable scenario. Approved native play is **[BLOCKED ON PHASE 0A]** until security/approval gates pass; report synthetic pacing separately from human experience.

Done when the bounded encounter/party behavior has measurable, repeatable source evidence and the specified native tests are independently accounted for; record the one remaining playtest if blocked. Expand regions only after the current solo slice passes; party acceptance is not a prerequisite.
