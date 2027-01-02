//! Phase 0B source-side simulation foundations.
//!
//! Provides a fixed-timestep tick accumulator, a party-ready actor registry,
//! generic targeting/threat tables, and a 4-slot party roster (1 protagonist +
//! up to 3 AI companions). Deliberately defines NO wire packet layouts; real
//! client packet integration remains gated behind Phase 0A verification.

#![allow(dead_code)] // Staged Phase 0B interfaces wired progressively in Phases 0B–2.

use crate::map::PLAYER_ACTOR_ID;
use std::collections::BTreeMap;
use std::time::Duration;

/// Fixed simulation step for the loopback map service (10 Hz).
pub const TICK_INTERVAL: Duration = Duration::from_millis(100);

/// Maximum number of AI companions accompanying the protagonist.
pub const MAX_COMPANIONS: usize = 3;

/// Maximum ticks processed in a single catch-up call to avoid runaway stalls.
const MAX_TICKS_PER_STEP: u64 = 10;

/// Opaque runtime actor identifier, distinct from persistent SQLite character IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Player,
    Companion,
    Monster,
    Npc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faction {
    Party,
    Hostile,
    Neutral,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vitals {
    pub hp: u32,
    pub max_hp: u32,
    pub mp: u32,
    pub max_mp: u32,
    pub sp: u32,
    pub max_sp: u32,
}

impl Vitals {
    pub fn is_downed(self) -> bool {
        self.hp == 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorState {
    pub id: ActorId,
    pub kind: ActorKind,
    pub faction: Faction,
    pub map_id: u32,
    pub x: u8,
    pub y: u8,
    pub direction: u8,
    pub vitals: Option<Vitals>,
}

/// 2017 `eco.exe` v1.239.0.1 (`0x8e5020`) actor ID ranges:
/// - `1..=9999`: `ActorPC`
/// - `10000..=19999` (`0x2710..=0x4e1f`, verified at `0x8e5416`): `ActorMob`
/// - `40000..=49999` (`0x9c40..=0xc34f`, verified at `0x8e5b64`): `ActorItem`
pub const FIRST_MOB_ACTOR_ID: u32 = 10_000;
pub const LAST_MOB_ACTOR_ID: u32 = 19_999;
pub const FIRST_ITEM_DROP_ACTOR_ID: u32 = 40_000;

/// Manages runtime actors for the map simulation.
///
/// Reserves `PLAYER_ACTOR_ID` for the protagonist, allocates monsters from
/// `FIRST_MOB_ACTOR_ID..=LAST_MOB_ACTOR_ID`, and allocates other actors above
/// `PLAYER_ACTOR_ID`.
pub struct ActorRegistry {
    next_id: u32,
    next_mob_id: u32,
    actors: BTreeMap<ActorId, ActorState>,
}

impl Default for ActorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ActorRegistry {
    pub fn new() -> Self {
        Self {
            next_id: PLAYER_ACTOR_ID + 1,
            next_mob_id: FIRST_MOB_ACTOR_ID,
            actors: BTreeMap::new(),
        }
    }

    pub fn insert_player(
        &mut self,
        map_id: u32,
        x: u8,
        y: u8,
        direction: u8,
        vitals: Option<Vitals>,
    ) -> ActorId {
        let id = ActorId(PLAYER_ACTOR_ID);
        self.actors.insert(
            id,
            ActorState {
                id,
                kind: ActorKind::Player,
                faction: Faction::Party,
                map_id,
                x,
                y,
                direction,
                vitals,
            },
        );
        id
    }

    pub fn spawn(
        &mut self,
        kind: ActorKind,
        faction: Faction,
        map_id: u32,
        x: u8,
        y: u8,
        direction: u8,
        vitals: Option<Vitals>,
    ) -> Option<ActorId> {
        if kind == ActorKind::Player {
            return None;
        }
        let id_value = if kind == ActorKind::Monster {
            if self.next_mob_id > LAST_MOB_ACTOR_ID {
                return None;
            }
            let id = self.next_mob_id;
            self.next_mob_id = self.next_mob_id.checked_add(1)?;
            id
        } else {
            let id = self.next_id;
            self.next_id = self.next_id.checked_add(1)?;
            id
        };
        let id = ActorId(id_value);
        self.actors.insert(
            id,
            ActorState {
                id,
                kind,
                faction,
                map_id,
                x,
                y,
                direction,
                vitals,
            },
        );
        Some(id)
    }

    pub fn get(&self, id: ActorId) -> Option<&ActorState> {
        self.actors.get(&id)
    }

    pub fn get_mut(&mut self, id: ActorId) -> Option<&mut ActorState> {
        self.actors.get_mut(&id)
    }

    pub fn remove(&mut self, id: ActorId) -> Option<ActorState> {
        self.actors.remove(&id)
    }

    pub fn len(&self) -> usize {
        self.actors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.actors.is_empty()
    }
}

/// Generic target for attacks, skills, heals, and AI directives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetRef {
    Actor(ActorId),
    Ground { map_id: u32, x: u8, y: u8 },
}

/// Per-monster threat table keyed by opaque `ActorId`, accommodating solo play
/// and 4-person AI parties identically.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreatTable {
    entries: BTreeMap<ActorId, u64>,
}

impl ThreatTable {
    pub fn add_threat(&mut self, actor: ActorId, amount: u64) {
        if amount == 0 {
            return;
        }
        let entry = self.entries.entry(actor).or_insert(0);
        *entry = entry.saturating_add(amount);
    }

    /// Returns the actor with the highest threat (lowest `ActorId` breaks ties).
    pub fn top_target(&self) -> Option<ActorId> {
        self.entries
            .iter()
            .max_by(|(id_a, threat_a), (id_b, threat_b)| {
                threat_a.cmp(threat_b).then_with(|| id_b.cmp(id_a))
            })
            .map(|(&id, _)| id)
    }

    pub fn remove_actor(&mut self, actor: ActorId) {
        self.entries.remove(&actor);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartyTactic {
    Focus,
    Defensive,
    Aggressive,
    Regroup,
}

/// Fixed 4-slot party roster: protagonist leader plus up to 3 AI companions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartyState {
    pub leader: ActorId,
    pub companions: [Option<ActorId>; MAX_COMPANIONS],
    pub tactic: PartyTactic,
}

impl PartyState {
    pub fn new_solo(leader: ActorId) -> Self {
        Self {
            leader,
            companions: [None; MAX_COMPANIONS],
            tactic: PartyTactic::Defensive,
        }
    }

    /// Adds a companion to the first empty slot. Returns `false` if already
    /// present, equal to the leader, or the 4-person party is full.
    pub fn add_companion(&mut self, companion: ActorId) -> bool {
        if companion == self.leader || self.companions.contains(&Some(companion)) {
            return false;
        }
        if let Some(slot) = self.companions.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(companion);
            true
        } else {
            false
        }
    }

    pub fn remove_companion(&mut self, companion: ActorId) -> bool {
        if let Some(slot) = self
            .companions
            .iter_mut()
            .find(|slot| **slot == Some(companion))
        {
            *slot = None;
            true
        } else {
            false
        }
    }

    pub fn members(&self) -> Vec<ActorId> {
        let mut out = Vec::with_capacity(1 + MAX_COMPANIONS);
        out.push(self.leader);
        for companion in self.companions.iter().flatten() {
            out.push(*companion);
        }
        out
    }

    pub fn active_count(&self) -> usize {
        1 + self.companions.iter().filter(|slot| slot.is_some()).count()
    }
}

/// Origin marker distinguishing synthetic technical-test portals from
/// verified canonical ECO warps loaded from external `warp.csv` data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortalOrigin {
    SyntheticTechnicalTest,
}

/// Directed tile-to-tile portal definition (source-side model only; does not
/// define or send unverified client warp packets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Portal {
    pub id: u32,
    pub origin: PortalOrigin,
    pub from_map: u32,
    pub from_x: u8,
    pub from_y: u8,
    pub to_map: u32,
    pub to_x: u8,
    pub to_y: u8,
    pub to_direction: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortalError {
    DuplicateId,
    DuplicateSourceTile,
    MissingSourceMap,
    MissingDestinationMap,
    SourceOutOfBounds,
    DestinationOutOfBounds,
    SourceBlocked,
    DestinationBlocked,
    InvalidDirection,
    SelfLoop,
}

/// Validated table of portals restricted to currently loaded maps.
#[derive(Clone, Debug, Default)]
pub struct PortalTable {
    by_source: BTreeMap<(u32, u8, u8), Portal>,
}

impl PortalTable {
    pub fn new(
        portals: Vec<Portal>,
        maps: &crate::terrain::Maps,
    ) -> Result<Self, PortalError> {
        let mut by_source = BTreeMap::new();
        let mut seen_ids = std::collections::BTreeSet::new();
        for portal in portals {
            if !seen_ids.insert(portal.id) {
                return Err(PortalError::DuplicateId);
            }
            if portal.to_direction >= 8 {
                return Err(PortalError::InvalidDirection);
            }
            if portal.from_map == portal.to_map
                && portal.from_x == portal.to_x
                && portal.from_y == portal.to_y
            {
                return Err(PortalError::SelfLoop);
            }
            let src_terrain = maps
                .get(portal.from_map)
                .filter(|_| portal.from_map != 0)
                .ok_or(PortalError::MissingSourceMap)?;
            let dst_terrain = maps
                .get(portal.to_map)
                .filter(|_| portal.to_map != 0)
                .ok_or(PortalError::MissingDestinationMap)?;
            let (sw, sh) = src_terrain.dimensions();
            if u16::from(portal.from_x) >= sw || u16::from(portal.from_y) >= sh {
                return Err(PortalError::SourceOutOfBounds);
            }
            let (dw, dh) = dst_terrain.dimensions();
            if u16::from(portal.to_x) >= dw || u16::from(portal.to_y) >= dh {
                return Err(PortalError::DestinationOutOfBounds);
            }
            if !src_terrain.passable(portal.from_x, portal.from_y) {
                return Err(PortalError::SourceBlocked);
            }
            if !dst_terrain.passable(portal.to_x, portal.to_y) {
                return Err(PortalError::DestinationBlocked);
            }
            let key = (portal.from_map, portal.from_x, portal.from_y);
            if by_source.insert(key, portal).is_some() {
                return Err(PortalError::DuplicateSourceTile);
            }
        }
        Ok(Self { by_source })
    }

    /// Synthetic bidirectional portals linking the two technical test maps
    /// (`20013003` GM/start room <-> `10023000` Up Town hub).
    /// Explicitly NOT canonical ECO story or `warp.csv` routes.
    pub fn technical_test_portals(maps: &crate::terrain::Maps) -> Result<Self, PortalError> {
        Self::new(
            vec![
                Portal {
                    id: 900_001,
                    origin: PortalOrigin::SyntheticTechnicalTest,
                    from_map: 20_013_003,
                    from_x: 63,
                    from_y: 58,
                    to_map: 10_023_000,
                    to_x: 130,
                    to_y: 139,
                    to_direction: 4,
                },
                Portal {
                    id: 900_002,
                    origin: PortalOrigin::SyntheticTechnicalTest,
                    from_map: 10_023_000,
                    from_x: 130,
                    from_y: 139,
                    to_map: 20_013_003,
                    to_x: 63,
                    to_y: 58,
                    to_direction: 0,
                },
            ],
            maps,
        )
    }

    pub fn lookup(&self, map_id: u32, x: u8, y: u8) -> Option<&Portal> {
        self.by_source.get(&(map_id, x, y))
    }

    pub fn len(&self) -> usize {
        self.by_source.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_source.is_empty()
    }
}

/// Maximum tile span allowed in a single swept movement step.
pub const MAX_SWEPT_MOVE_STEPS: u16 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweptMoveError {
    OutOfBounds,
    StartBlocked,
    DestinationBlocked,
    ObstacleInPath,
    DiagonalCornerBlocked,
    PathTooLong,
}

/// Checks every tile along an integer Bresenham segment from `from` to `to`,
/// rejecting out-of-bounds endpoints, blocked tiles, diagonal corner clipping,
/// and paths exceeding `MAX_SWEPT_MOVE_STEPS`.
///
/// Source-side simulation helper only — NOT yet wired into live `protocol.rs`
/// movement validation pending Phase 0A real-client pathing verification.
pub fn validate_swept_move(
    terrain: &crate::terrain::Terrain,
    from: (u8, u8),
    to: (u8, u8),
) -> Result<(), SweptMoveError> {
    let (width, height) = terrain.dimensions();
    if u16::from(from.0) >= width
        || u16::from(from.1) >= height
        || u16::from(to.0) >= width
        || u16::from(to.1) >= height
    {
        return Err(SweptMoveError::OutOfBounds);
    }
    let dx = i32::from(to.0).abs_diff(i32::from(from.0)) as u16;
    let dy = i32::from(to.1).abs_diff(i32::from(from.1)) as u16;
    if dx.max(dy) > MAX_SWEPT_MOVE_STEPS {
        return Err(SweptMoveError::PathTooLong);
    }
    if !terrain.passable(from.0, from.1) {
        return Err(SweptMoveError::StartBlocked);
    }
    if !terrain.passable(to.0, to.1) {
        return Err(SweptMoveError::DestinationBlocked);
    }
    if from == to {
        return Ok(());
    }

    let mut x = i32::from(from.0);
    let mut y = i32::from(from.1);
    let x1 = i32::from(to.0);
    let y1 = i32::from(to.1);
    let dx = (x1 - x).abs();
    let dy = (y1 - y).abs();
    let sx = if x < x1 { 1 } else { -1 };
    let sy = if y < y1 { 1 } else { -1 };
    let mut err = dx - dy;

    while (x, y) != (x1, y1) {
        let prev_x = x;
        let prev_y = y;
        let e2 = err * 2;
        if e2 >= -dy {
            err -= dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        if x != prev_x && y != prev_y {
            if !terrain.passable(x as u8, prev_y as u8)
                || !terrain.passable(prev_x as u8, y as u8)
            {
                return Err(SweptMoveError::DiagonalCornerBlocked);
            }
        }
        if (x, y) != (x1, y1) && !terrain.passable(x as u8, y as u8) {
            return Err(SweptMoveError::ObstacleInPath);
        }
    }
    Ok(())
}

/// Origin marker distinguishing synthetic technical-test dialogues from
/// verified canonical ECO story scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogueOrigin {
    SyntheticTechnicalTest,
}

/// Map-scoped static NPC dialogue definition using the verified 6-packet
/// `[0x05dc, 0x05e8, 0x03f8, 0x03f7, 0x03f9, 0x05dd]` exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcDialogueSpec {
    pub map_id: u32,
    pub event_id: u32,
    pub title: &'static str,
    pub lines: &'static [&'static str],
    pub motion: u16,
    pub origin: DialogueOrigin,
}

/// Table of map-scoped NPC dialogues.
#[derive(Clone, Debug, Default)]
pub struct DialogueTable {
    entries: BTreeMap<(u32, u32), NpcDialogueSpec>,
}

impl DialogueTable {
    /// Explicitly synthetic technical-test dialogues for two NPCs verified in
    /// `eco_jp` `npc.csv` on map `20013003` (`11000153`, `11001738`).
    /// NOT canonical opening story dialogue.
    pub fn technical_test_dialogues() -> Self {
        let mut entries = BTreeMap::new();
        for spec in [
            NpcDialogueSpec {
                map_id: 20_013_003,
                event_id: 11_000_153,
                title: "Masha",
                lines: &["Technical test room 20013003. Masha dialogue test active."],
                motion: 131,
                origin: DialogueOrigin::SyntheticTechnicalTest,
            },
            NpcDialogueSpec {
                map_id: 20_013_003,
                event_id: 11_001_738,
                title: "Rebirth Test",
                lines: &["Technical test room 20013003. NPC dialogue test active."],
                motion: 131,
                origin: DialogueOrigin::SyntheticTechnicalTest,
            },
        ] {
            entries.insert((spec.map_id, spec.event_id), spec);
        }
        Self { entries }
    }

    pub fn lookup(&self, map_id: u32, event_id: u32) -> Option<&NpcDialogueSpec> {
        self.entries.get(&(map_id, event_id))
    }
}

/// Explicitly synthetic technical-test quest & PvE encounter constants on map `20013003`.
/// NOT canonical opening story content.
pub const SYNTHETIC_TEST_QUEST_ID: u32 = 10_000_001;
pub const SYNTHETIC_TEST_QUEST_MAP_ID: u32 = 20_013_003;
pub const SYNTHETIC_TEST_QUEST_GIVER_NPC: u32 = 11_000_153; // Masha
pub const SYNTHETIC_TEST_QUEST_TARGET_NPC: u32 = 11_001_738; // Rebirth Test
pub const SYNTHETIC_TEST_QUEST_GOLD_REWARD: u32 = 80;

pub const SYNTHETIC_TEST_MOB_ID: u32 = 10_000_000; // Pururu (synthetic test target)
pub const SYNTHETIC_TEST_MOB_SPAWN: (u8, u8) = (63, 65);
pub const SYNTHETIC_TEST_MOB_MAX_HP: u32 = 30;
pub const SYNTHETIC_TEST_MOB_SPEED: u16 = 300;
pub const SYNTHETIC_TEST_MOB_DAMAGE: u32 = 6;
pub const SYNTHETIC_TEST_PLAYER_DAMAGE: u32 = 10;
pub const SYNTHETIC_TEST_MOB_EXP_REWARD: u32 = 20;
pub const SYNTHETIC_TEST_LOOT_ITEM_ID: u32 = 10_002_800; // Apple x1 (verified in eco_jp item.csv)
pub const PLAYER_SAFE_REVIVE_TILE: (u8, u8) = (62, 64);

pub const PLAYER_ATTACK_COOLDOWN_TICKS: u64 = 8; // 800 ms
pub const MOB_ATTACK_COOLDOWN_TICKS: u64 = 15; // 1.5 s
pub const MOB_RESPAWN_TICKS: u64 = 50; // 5.0 s
pub const MELEE_RANGE_TILES: u8 = 3;
pub const AGGRO_RANGE_TILES: u8 = 8;
pub const LOOT_PICKUP_RANGE_TILES: u8 = 4;

/// A single dropped loot item on the map waiting to be picked up via `0x07e4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroundDrop {
    pub id: u32,
    pub map_id: u32,
    pub item_id: u32,
    pub count: u16,
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerAttackOutcome {
    OutOfRange,
    Cooldown,
    InvalidTarget,
    Hit {
        target_id: u32,
        damage: u32,
        remaining_hp: u32,
    },
    Killed {
        target_id: u32,
        damage: u32,
        drop: GroundDrop,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterEvent {
    MobMoved {
        actor_id: u32,
        x: u8,
        y: u8,
        direction: u16,
    },
    MobAttackedPlayer {
        attacker_id: u32,
        target_id: u32,
        damage: u32,
        remaining_hp: u32,
        player_revived: bool,
        revive_x: u8,
        revive_y: u8,
    },
    MobRespawned {
        actor_id: u32,
        mob_id: u32,
        x: u8,
        y: u8,
        hp: u32,
        max_hp: u32,
    },
}

/// Pending NPC choice-menu action waiting for client `0x05f7` response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingChoiceKind {
    AcceptSyntheticQuest,
    ClaimSyntheticQuestReward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingNpcChoice {
    pub event_id: u32,
    pub kind: PendingChoiceKind,
}

/// Fixed-timestep map simulation core (source-side foundation).
pub struct Simulation {
    tick_count: u64,
    accumulated: Duration,
    pub actors: ActorRegistry,
    pub party: Option<PartyState>,
    pub threats: BTreeMap<ActorId, ThreatTable>,
    active_event: Option<u32>,
    pending_choice: Option<PendingNpcChoice>,
    completed_events: u64,
    synthetic_mob_id: Option<ActorId>,
    mob_respawn_at_tick: Option<u64>,
    mob_next_action_tick: u64,
    player_next_attack_tick: u64,
    next_drop_id: u32,
    ground_drops: BTreeMap<u32, GroundDrop>,
    pending_events: Vec<EncounterEvent>,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

impl Simulation {
    pub fn new() -> Self {
        Self {
            tick_count: 0,
            accumulated: Duration::ZERO,
            actors: ActorRegistry::new(),
            party: None,
            threats: BTreeMap::new(),
            active_event: None,
            pending_choice: None,
            completed_events: 0,
            synthetic_mob_id: None,
            mob_respawn_at_tick: None,
            mob_next_action_tick: 0,
            player_next_attack_tick: 0,
            next_drop_id: FIRST_ITEM_DROP_ACTOR_ID,
            ground_drops: BTreeMap::new(),
            pending_events: Vec::new(),
        }
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    pub fn active_event(&self) -> Option<u32> {
        self.active_event
    }

    pub fn pending_choice(&self) -> Option<PendingNpcChoice> {
        self.pending_choice
    }

    pub fn set_pending_choice(&mut self, event_id: u32, kind: PendingChoiceKind) {
        self.pending_choice = Some(PendingNpcChoice { event_id, kind });
    }

    pub fn take_pending_choice(&mut self) -> Option<PendingNpcChoice> {
        self.pending_choice.take()
    }

    pub fn completed_events(&self) -> u64 {
        self.completed_events
    }

    /// Marks an NPC event active if no other event is currently in progress.
    pub fn begin_npc_event(&mut self, event_id: u32) -> bool {
        if self.active_event.is_some() {
            return false;
        }
        self.active_event = Some(event_id);
        true
    }

    /// Completes the active NPC event only when `event_id` matches.
    pub fn finish_npc_event(&mut self, event_id: u32) -> bool {
        if self.active_event == Some(event_id) {
            self.active_event = None;
            self.completed_events = self.completed_events.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Clears all session-scoped runtime state (actors, party, threat tables,
    /// and NPC event state) while preserving the monotonic simulation tick counter.
    pub fn reset_session(&mut self) {
        self.actors = ActorRegistry::new();
        self.party = None;
        self.threats.clear();
        self.active_event = None;
        self.pending_choice = None;
        self.completed_events = 0;
        self.synthetic_mob_id = None;
        self.mob_respawn_at_tick = None;
        self.mob_next_action_tick = 0;
        self.player_next_attack_tick = 0;
        self.next_drop_id = FIRST_ITEM_DROP_ACTOR_ID;
        self.ground_drops.clear();
        self.pending_events.clear();
    }

    pub fn synthetic_mob_id(&self) -> Option<ActorId> {
        self.synthetic_mob_id
    }

    pub fn drain_encounter_events(&mut self) -> Vec<EncounterEvent> {
        std::mem::take(&mut self.pending_events)
    }

    /// Spawns the single synthetic Pururu test monster on `20013003` if absent.
    pub fn spawn_synthetic_test_mob(&mut self) -> Option<ActorState> {
        if let Some(id) = self.synthetic_mob_id {
            return self.actors.get(id).cloned();
        }
        let id = self.actors.spawn(
            ActorKind::Monster,
            Faction::Hostile,
            SYNTHETIC_TEST_QUEST_MAP_ID,
            SYNTHETIC_TEST_MOB_SPAWN.0,
            SYNTHETIC_TEST_MOB_SPAWN.1,
            0,
            Some(Vitals {
                hp: SYNTHETIC_TEST_MOB_MAX_HP,
                max_hp: SYNTHETIC_TEST_MOB_MAX_HP,
                mp: 0,
                max_mp: 0,
                sp: 0,
                max_sp: 0,
            }),
        )?;
        self.synthetic_mob_id = Some(id);
        self.mob_respawn_at_tick = None;
        self.mob_next_action_tick = self.tick_count;
        self.threats.insert(id, ThreatTable::default());
        self.actors.get(id).cloned()
    }

    /// Processes a player basic point-and-click attack against `target`.
    pub fn player_attack(&mut self, target: TargetRef) -> PlayerAttackOutcome {
        let TargetRef::Actor(target_id) = target else {
            return PlayerAttackOutcome::InvalidTarget;
        };
        if self.tick_count < self.player_next_attack_tick {
            return PlayerAttackOutcome::Cooldown;
        }
        let Some(player) = self.actors.get(ActorId(PLAYER_ACTOR_ID)).cloned() else {
            return PlayerAttackOutcome::InvalidTarget;
        };
        let Some(mob) = self.actors.get(target_id).cloned() else {
            return PlayerAttackOutcome::InvalidTarget;
        };
        if mob.kind != ActorKind::Monster || mob.faction != Faction::Hostile || mob.map_id != player.map_id {
            return PlayerAttackOutcome::InvalidTarget;
        }
        let dist = chebyshev_distance(player.x, player.y, mob.x, mob.y);
        if dist > MELEE_RANGE_TILES {
            return PlayerAttackOutcome::OutOfRange;
        }
        self.player_next_attack_tick = self.tick_count.saturating_add(PLAYER_ATTACK_COOLDOWN_TICKS);
        let remaining_hp = {
            let entry = self.actors.get_mut(target_id).expect("mob exists");
            let vitals = entry.vitals.as_mut().expect("mob has vitals");
            vitals.hp = vitals.hp.saturating_sub(SYNTHETIC_TEST_PLAYER_DAMAGE);
            vitals.hp
        };
        self.threats
            .entry(target_id)
            .or_default()
            .add_threat(player.id, u64::from(SYNTHETIC_TEST_PLAYER_DAMAGE));
        if remaining_hp == 0 {
            self.actors.remove(target_id);
            self.threats.remove(&target_id);
            if self.synthetic_mob_id == Some(target_id) {
                self.synthetic_mob_id = None;
                self.mob_respawn_at_tick = Some(self.tick_count.saturating_add(MOB_RESPAWN_TICKS));
            }
            let drop_id = self.next_drop_id;
            self.next_drop_id = self.next_drop_id.saturating_add(1);
            let drop = GroundDrop {
                id: drop_id,
                map_id: mob.map_id,
                item_id: SYNTHETIC_TEST_LOOT_ITEM_ID,
                count: 1,
                x: mob.x,
                y: mob.y,
            };
            self.ground_drops.insert(drop.id, drop);
            PlayerAttackOutcome::Killed {
                target_id: target_id.0,
                damage: SYNTHETIC_TEST_PLAYER_DAMAGE,
                drop,
            }
        } else {
            PlayerAttackOutcome::Hit {
                target_id: target_id.0,
                damage: SYNTHETIC_TEST_PLAYER_DAMAGE,
                remaining_hp,
            }
        }
    }

    /// Picks up a dropped item atomically so duplicate pickup requests fail.
    pub fn pickup_ground_drop(&mut self, drop_id: u32) -> Result<GroundDrop, &'static str> {
        let Some(player) = self.actors.get(ActorId(PLAYER_ACTOR_ID)) else {
            return Err("player not active");
        };
        let Some(drop) = self.ground_drops.get(&drop_id).copied() else {
            return Err("drop not found");
        };
        if drop.map_id != player.map_id {
            return Err("drop on different map");
        }
        if chebyshev_distance(player.x, player.y, drop.x, drop.y) > LOOT_PICKUP_RANGE_TILES {
            return Err("drop out of range");
        }
        Ok(self.ground_drops.remove(&drop_id).expect("drop existed"))
    }

    fn tick_synthetic_encounter(&mut self) {
        // Respawn dead synthetic mob after cooldown.
        if self.synthetic_mob_id.is_none() {
            if let Some(at) = self.mob_respawn_at_tick {
                if self.tick_count >= at {
                    if let Some(mob) = self.spawn_synthetic_test_mob() {
                        let vitals = mob.vitals.expect("mob has vitals");
                        self.pending_events.push(EncounterEvent::MobRespawned {
                            actor_id: mob.id.0,
                            mob_id: SYNTHETIC_TEST_MOB_ID,
                            x: mob.x,
                            y: mob.y,
                            hp: vitals.hp,
                            max_hp: vitals.max_hp,
                        });
                    }
                }
            }
            return;
        }
        let Some(mob_id) = self.synthetic_mob_id else {
            return;
        };
        if self.tick_count < self.mob_next_action_tick {
            return;
        }
        let Some(top_target) = self.threats.get(&mob_id).and_then(ThreatTable::top_target) else {
            return;
        };
        let (Some(mob), Some(target)) = (
            self.actors.get(mob_id).cloned(),
            self.actors.get(top_target).cloned(),
        ) else {
            if let Some(t) = self.threats.get_mut(&mob_id) {
                t.remove_actor(top_target);
            }
            return;
        };
        if mob.map_id != target.map_id {
            if let Some(t) = self.threats.get_mut(&mob_id) {
                t.remove_actor(top_target);
            }
            return;
        }
        let dist = chebyshev_distance(mob.x, mob.y, target.x, target.y);
        if dist > AGGRO_RANGE_TILES {
            if let Some(t) = self.threats.get_mut(&mob_id) {
                t.clear();
            }
            return;
        }
        if dist <= MELEE_RANGE_TILES {
            self.mob_next_action_tick = self.tick_count.saturating_add(MOB_ATTACK_COOLDOWN_TICKS);
            let mut revived = false;
            let remaining_hp = if let Some(entry) = self.actors.get_mut(top_target) {
                if let Some(vitals) = entry.vitals.as_mut() {
                    vitals.hp = vitals.hp.saturating_sub(SYNTHETIC_TEST_MOB_DAMAGE);
                    if vitals.hp == 0 {
                        revived = true;
                        vitals.hp = vitals.max_hp;
                        entry.x = PLAYER_SAFE_REVIVE_TILE.0;
                        entry.y = PLAYER_SAFE_REVIVE_TILE.1;
                    }
                    vitals.hp
                } else {
                    0
                }
            } else {
                0
            };
            if revived {
                if let Some(t) = self.threats.get_mut(&mob_id) {
                    t.clear();
                }
                if let Some(m) = self.actors.get_mut(mob_id) {
                    if let Some(v) = m.vitals.as_mut() {
                        v.hp = v.max_hp;
                    }
                    m.x = SYNTHETIC_TEST_MOB_SPAWN.0;
                    m.y = SYNTHETIC_TEST_MOB_SPAWN.1;
                }
            }
            self.pending_events.push(EncounterEvent::MobAttackedPlayer {
                attacker_id: mob_id.0,
                target_id: top_target.0,
                damage: SYNTHETIC_TEST_MOB_DAMAGE,
                remaining_hp,
                player_revived: revived,
                revive_x: PLAYER_SAFE_REVIVE_TILE.0,
                revive_y: PLAYER_SAFE_REVIVE_TILE.1,
            });
        } else {
            // Chase one tile closer to top-threat target.
            let dx = i16::from(target.x) - i16::from(mob.x);
            let dy = i16::from(target.y) - i16::from(mob.y);
            let nx = (i16::from(mob.x) + dx.signum()) as u8;
            let ny = (i16::from(mob.y) + dy.signum()) as u8;
            let dir = direction_degrees(dx.signum(), dy.signum());
            if let Some(m) = self.actors.get_mut(mob_id) {
                m.x = nx;
                m.y = ny;
                m.direction = (dir / 45) as u8;
            }
            self.mob_next_action_tick = self.tick_count.saturating_add(5);
            self.pending_events.push(EncounterEvent::MobMoved {
                actor_id: mob_id.0,
                x: nx,
                y: ny,
                direction: dir,
            });
        }
    }

    /// Initializes a clean single-player session for the authenticated
    /// protagonist, wiping any prior actors, companions, or threat entries.
    pub fn enter_character(
        &mut self,
        map_id: u32,
        x: u8,
        y: u8,
        direction: u8,
        vitals: Option<Vitals>,
    ) -> ActorId {
        self.reset_session();
        let leader = self
            .actors
            .insert_player(map_id, x, y, direction, vitals);
        self.party = Some(PartyState::new_solo(leader));
        leader
    }

    /// Keeps the active protagonist actor's map/position/direction in sync.
    pub fn sync_player_position(&mut self, map_id: u32, x: u8, y: u8, direction: u8) {
        if let Some(actor) = self.actors.get_mut(ActorId(PLAYER_ACTOR_ID)) {
            actor.map_id = map_id;
            actor.x = x;
            actor.y = y;
            actor.direction = direction;
        }
    }

    /// Advances the fixed-timestep accumulator by `dt` and returns how many
    /// simulation ticks fired (capped at `MAX_TICKS_PER_STEP` per call).
    pub fn step(&mut self, dt: Duration) -> u64 {
        self.accumulated = self.accumulated.saturating_add(dt);
        let mut fired = 0u64;
        while self.accumulated >= TICK_INTERVAL && fired < MAX_TICKS_PER_STEP {
            self.accumulated -= TICK_INTERVAL;
            self.tick_count = self.tick_count.saturating_add(1);
            self.tick_synthetic_encounter();
            fired += 1;
        }
        if fired == MAX_TICKS_PER_STEP && self.accumulated >= TICK_INTERVAL {
            self.accumulated = Duration::ZERO;
        }
        fired
    }
}

fn chebyshev_distance(x0: u8, y0: u8, x1: u8, y1: u8) -> u8 {
    x0.abs_diff(x1).max(y0.abs_diff(y1))
}

fn direction_degrees(dx: i16, dy: i16) -> u16 {
    match (dx, dy) {
        (0, -1) => 0,
        (1, -1) => 45,
        (1, 0) => 90,
        (1, 1) => 135,
        (0, 1) => 180,
        (-1, 1) => 225,
        (-1, 0) => 270,
        (-1, -1) => 315,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_timestep_accumulates_and_caps_catchup() {
        let mut sim = Simulation::new();
        assert_eq!(sim.step(Duration::from_millis(40)), 0);
        assert_eq!(sim.step(Duration::from_millis(60)), 1);
        assert_eq!(sim.tick_count(), 1);
        assert_eq!(sim.step(Duration::from_millis(250)), 2);
        assert_eq!(sim.tick_count(), 3);
        assert_eq!(sim.step(Duration::from_secs(5)), MAX_TICKS_PER_STEP);
        assert_eq!(sim.tick_count(), 3 + MAX_TICKS_PER_STEP);
        assert_eq!(sim.step(Duration::from_millis(50)), 0);
    }

    #[test]
    fn synthetic_mob_spawn_combat_loot_double_pickup_and_respawn() {
        let mut sim = Simulation::new();
        sim.enter_character(
            SYNTHETIC_TEST_QUEST_MAP_ID,
            62,
            64,
            0,
            Some(Vitals {
                hp: 86,
                max_hp: 86,
                mp: 40,
                max_mp: 40,
                sp: 40,
                max_sp: 40,
            }),
        );
        let mob = sim.spawn_synthetic_test_mob().expect("spawns mob");
        assert_eq!(sim.spawn_synthetic_test_mob().unwrap().id, mob.id);
        assert_eq!(mob.kind, ActorKind::Monster);
        assert!(
            (FIRST_MOB_ACTOR_ID..=LAST_MOB_ACTOR_ID).contains(&mob.id.0),
            "mob actor ID {} must be in 2017 client ActorMob range",
            mob.id.0
        );

        // Out of range check.
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, 75, 75, 0);
        assert_eq!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::OutOfRange
        );

        // Move adjacent and hit 3 times respecting cooldown.
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, 62, 64, 0);
        assert_eq!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::Hit {
                target_id: mob.id.0,
                damage: 10,
                remaining_hp: 20,
            }
        );
        assert_eq!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::Cooldown
        );
        for _ in 0..PLAYER_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert_eq!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::Hit {
                target_id: mob.id.0,
                damage: 10,
                remaining_hp: 10,
            }
        );
        for _ in 0..PLAYER_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        let drop = match sim.player_attack(TargetRef::Actor(mob.id)) {
            PlayerAttackOutcome::Killed {
                target_id,
                damage,
                drop,
            } => {
                assert_eq!(target_id, mob.id.0);
                assert_eq!(damage, 10);
                drop
            }
            other => panic!("expected Killed, got {other:?}"),
        };
        assert_eq!(sim.synthetic_mob_id(), None);
        assert_eq!(drop.item_id, SYNTHETIC_TEST_LOOT_ITEM_ID);
        assert_eq!(drop.count, 1);
        assert!(
            drop.id >= FIRST_ITEM_DROP_ACTOR_ID,
            "drop actor ID {} must be in 2017 client ActorItem range",
            drop.id
        );

        // Pickup succeeds once, second pickup fails.
        assert_eq!(sim.pickup_ground_drop(drop.id).unwrap(), drop);
        assert!(sim.pickup_ground_drop(drop.id).is_err());

        // Mob respawns after MOB_RESPAWN_TICKS.
        sim.drain_encounter_events();
        for _ in 0..MOB_RESPAWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert!(sim.synthetic_mob_id().is_some());
        let events = sim.drain_encounter_events();
        assert!(events
            .iter()
            .any(|e| matches!(e, EncounterEvent::MobRespawned { .. })));

        // Reset session clears mob, drops, and pending events.
        sim.reset_session();
        assert_eq!(sim.synthetic_mob_id(), None);
        assert!(sim.drain_encounter_events().is_empty());
    }

    #[test]
    fn synthetic_mob_retaliates_chases_leashes_and_revives_player() {
        let mut sim = Simulation::new();
        sim.enter_character(
            SYNTHETIC_TEST_QUEST_MAP_ID,
            62,
            64,
            0,
            Some(Vitals {
                hp: 10,
                max_hp: 86,
                mp: 40,
                max_mp: 40,
                sp: 40,
                max_sp: 40,
            }),
        );
        let mob = sim.spawn_synthetic_test_mob().unwrap();
        assert!(matches!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::Hit { .. }
        ));
        // Wait for mob melee retaliation (6 dmg -> 4 HP).
        sim.step(TICK_INTERVAL);
        let events = sim.drain_encounter_events();
        assert!(events.iter().any(|e| matches!(
            e,
            EncounterEvent::MobAttackedPlayer {
                damage: 6,
                remaining_hp: 4,
                player_revived: false,
                ..
            }
        )));
        // Move to distance 5 (> melee 3, <= aggro 8) so mob chases.
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, 68, 65, 0);
        for _ in 0..MOB_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert!(sim
            .drain_encounter_events()
            .iter()
            .any(|e| matches!(e, EncounterEvent::MobMoved { .. })));

        // Move back next to mob so next attack downs and safely revives player.
        let m = sim.actors.get(mob.id).unwrap();
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, m.x, m.y, 0);
        for _ in 0..MOB_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert!(sim.drain_encounter_events().iter().any(|e| matches!(
            e,
            EncounterEvent::MobAttackedPlayer {
                remaining_hp: 86,
                player_revived: true,
                ..
            }
        )));
        assert_eq!(sim.threats.get(&mob.id).unwrap().top_target(), None);

        // Re-aggro and leash beyond AGGRO_RANGE_TILES.
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, 62, 64, 0);
        for _ in 0..PLAYER_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert!(matches!(
            sim.player_attack(TargetRef::Actor(mob.id)),
            PlayerAttackOutcome::Hit { .. }
        ));
        sim.sync_player_position(SYNTHETIC_TEST_QUEST_MAP_ID, 90, 90, 0);
        for _ in 0..MOB_ATTACK_COOLDOWN_TICKS {
            sim.step(TICK_INTERVAL);
        }
        assert_eq!(sim.threats.get(&mob.id).unwrap().top_target(), None);
    }

    #[test]
    fn actor_registry_reserves_player_id_and_manages_actors() {
        let mut registry = ActorRegistry::new();
        let vitals = Vitals {
            hp: 100,
            max_hp: 100,
            mp: 50,
            max_mp: 50,
            sp: 40,
            max_sp: 40,
        };
        assert!(!vitals.is_downed());
        let player = registry.insert_player(10023000, 130, 139, 4, Some(vitals));
        assert_eq!(player, ActorId(PLAYER_ACTOR_ID));
        assert!(registry
            .spawn(
                ActorKind::Player,
                Faction::Party,
                10023000,
                130,
                139,
                0,
                None
            )
            .is_none());
        let mob = registry
            .spawn(
                ActorKind::Monster,
                Faction::Hostile,
                10023000,
                132,
                140,
                0,
                Some(Vitals {
                    hp: 0,
                    ..vitals
                }),
            )
            .unwrap();
        assert_ne!(mob, player);
        assert!(registry.get(mob).unwrap().vitals.unwrap().is_downed());
        assert_eq!(registry.len(), 2);
        registry.remove(mob).unwrap();
        assert_eq!(registry.len(), 1);
        assert!(!registry.is_empty());
    }

    #[test]
    fn threat_table_orders_breaks_ties_and_cleans_up() {
        let mut table = ThreatTable::default();
        let leader = ActorId(PLAYER_ACTOR_ID);
        let ally_a = ActorId(PLAYER_ACTOR_ID + 1);
        let ally_b = ActorId(PLAYER_ACTOR_ID + 2);
        assert_eq!(table.top_target(), None);
        table.add_threat(leader, 0);
        assert_eq!(table.top_target(), None);
        table.add_threat(ally_b, 50);
        table.add_threat(ally_a, 50);
        assert_eq!(table.top_target(), Some(ally_a));
        table.add_threat(leader, 80);
        assert_eq!(table.top_target(), Some(leader));
        table.remove_actor(leader);
        assert_eq!(table.top_target(), Some(ally_a));
        table.clear();
        assert_eq!(table.top_target(), None);
    }

    #[test]
    fn party_state_enforces_four_slots_and_deduplicates() {
        let leader = ActorId(PLAYER_ACTOR_ID);
        let c1 = ActorId(PLAYER_ACTOR_ID + 1);
        let c2 = ActorId(PLAYER_ACTOR_ID + 2);
        let c3 = ActorId(PLAYER_ACTOR_ID + 3);
        let c4 = ActorId(PLAYER_ACTOR_ID + 4);
        let mut party = PartyState::new_solo(leader);
        assert_eq!(party.active_count(), 1);
        assert_eq!(party.members(), vec![leader]);
        assert!(!party.add_companion(leader));
        assert!(party.add_companion(c1));
        assert!(!party.add_companion(c1));
        assert!(party.add_companion(c2));
        assert!(party.add_companion(c3));
        assert!(!party.add_companion(c4));
        assert_eq!(party.active_count(), 4);
        assert_eq!(party.members(), vec![leader, c1, c2, c3]);
        assert!(party.remove_companion(c2));
        assert!(!party.remove_companion(c2));
        assert!(party.add_companion(c4));
        assert_eq!(party.members(), vec![leader, c1, c4, c3]);
    }

    #[test]
    fn session_reset_and_reentry_clear_stale_actors_party_and_threats() {
        let mut sim = Simulation::new();
        let ticks = sim.step(Duration::from_millis(250));
        assert_eq!(ticks, 2);

        let leader = sim.enter_character(20_013_003, 63, 58, 0, None);
        let ally = sim
            .actors
            .spawn(ActorKind::Companion, Faction::Party, 20_013_003, 62, 58, 0, None)
            .unwrap();
        let mob = sim
            .actors
            .spawn(ActorKind::Monster, Faction::Hostile, 20_013_003, 61, 60, 0, None)
            .unwrap();
        assert!(sim.party.as_mut().unwrap().add_companion(ally));
        sim.threats.entry(mob).or_default().add_threat(leader, 25);

        sim.sync_player_position(10_023_000, 130, 139, 4);
        let player = sim.actors.get(leader).unwrap();
        assert_eq!((player.map_id, player.x, player.y, player.direction), (10_023_000, 130, 139, 4));

        // Re-entering clears stale companion, monster, and threat entries.
        let reentered = sim.enter_character(10_023_000, 131, 139, 2, None);
        assert_eq!(reentered, leader);
        assert_eq!(sim.actors.len(), 1);
        assert!(sim.actors.get(ally).is_none());
        assert!(sim.actors.get(mob).is_none());
        assert!(sim.threats.is_empty());
        assert_eq!(sim.party.as_ref().unwrap().active_count(), 1);
        assert_eq!(sim.tick_count(), 2);

        // Full session reset leaves no active actors or party.
        sim.reset_session();
        assert!(sim.actors.is_empty());
        assert!(sim.party.is_none());
        assert!(sim.threats.is_empty());
        assert_eq!(sim.tick_count(), 2);
    }

    fn open_grid(map_id: u32, width: u16, height: u16) -> crate::terrain::Terrain {
        crate::terrain::Terrain::from_walkable(
            map_id,
            width,
            height,
            vec![2u8; usize::from(width) * usize::from(height)],
        )
    }

    #[test]
    fn technical_test_portals_validate_real_extracted_maps() {
        let maps = crate::terrain::Maps::load(&[
            std::path::Path::new("data/20013003.map"),
            std::path::Path::new("data/10023000.map"),
        ])
        .unwrap();
        let table = PortalTable::technical_test_portals(&maps).unwrap();
        assert_eq!(table.len(), 2);
        assert!(!table.is_empty());
        let p1 = table.lookup(20_013_003, 63, 58).unwrap();
        assert_eq!(p1.origin, PortalOrigin::SyntheticTechnicalTest);
        assert_eq!((p1.to_map, p1.to_x, p1.to_y, p1.to_direction), (10_023_000, 130, 139, 4));
        let p2 = table.lookup(10_023_000, 130, 139).unwrap();
        assert_eq!(p2.origin, PortalOrigin::SyntheticTechnicalTest);
        assert_eq!((p2.to_map, p2.to_x, p2.to_y, p2.to_direction), (20_013_003, 63, 58, 0));
        assert!(table.lookup(10_023_000, 131, 139).is_none());
    }

    #[test]
    fn portal_table_rejects_invalid_missing_oob_blocked_duplicate_and_self_loop() {
        let mut t1_cells = vec![2u8; 16];
        t1_cells[0] = 0; // (0,0) blocked
        let mut t2_cells = vec![2u8; 16];
        t2_cells[1] = 0; // (1,0) blocked
        let mut maps = crate::terrain::Maps::default();
        maps.insert(crate::terrain::Terrain::from_walkable(100, 4, 4, t1_cells))
            .unwrap();
        maps.insert(crate::terrain::Terrain::from_walkable(200, 4, 4, t2_cells))
            .unwrap();

        let base = Portal {
            id: 1,
            origin: PortalOrigin::SyntheticTechnicalTest,
            from_map: 100,
            from_x: 1,
            from_y: 1,
            to_map: 200,
            to_x: 2,
            to_y: 2,
            to_direction: 0,
        };
        assert_eq!(
            PortalTable::new(vec![base, base], &maps).unwrap_err(),
            PortalError::DuplicateId
        );
        assert_eq!(
            PortalTable::new(
                vec![base, Portal { id: 2, to_x: 3, ..base }],
                &maps
            )
            .unwrap_err(),
            PortalError::DuplicateSourceTile
        );
        assert_eq!(
            PortalTable::new(vec![Portal { from_map: 999, ..base }], &maps).unwrap_err(),
            PortalError::MissingSourceMap
        );
        assert_eq!(
            PortalTable::new(vec![Portal { to_map: 999, ..base }], &maps).unwrap_err(),
            PortalError::MissingDestinationMap
        );
        assert_eq!(
            PortalTable::new(vec![Portal { from_x: 4, ..base }], &maps).unwrap_err(),
            PortalError::SourceOutOfBounds
        );
        assert_eq!(
            PortalTable::new(vec![Portal { to_y: 4, ..base }], &maps).unwrap_err(),
            PortalError::DestinationOutOfBounds
        );
        assert_eq!(
            PortalTable::new(vec![Portal { from_x: 0, from_y: 0, ..base }], &maps).unwrap_err(),
            PortalError::SourceBlocked
        );
        assert_eq!(
            PortalTable::new(vec![Portal { to_x: 1, to_y: 0, ..base }], &maps).unwrap_err(),
            PortalError::DestinationBlocked
        );
        assert_eq!(
            PortalTable::new(vec![Portal { to_direction: 8, ..base }], &maps).unwrap_err(),
            PortalError::InvalidDirection
        );
        assert_eq!(
            PortalTable::new(
                vec![Portal {
                    to_map: 100,
                    to_x: 1,
                    to_y: 1,
                    ..base
                }],
                &maps
            )
            .unwrap_err(),
            PortalError::SelfLoop
        );
    }

    #[test]
    fn swept_move_rejects_tunneling_diagonal_corners_oob_and_long_paths() {
        // Basic valid straight, zero-length, and diagonal moves.
        let open = open_grid(1, 40, 40);
        assert_eq!(validate_swept_move(&open, (2, 2), (2, 2)), Ok(()));
        assert_eq!(validate_swept_move(&open, (2, 2), (8, 2)), Ok(()));
        assert_eq!(validate_swept_move(&open, (2, 2), (6, 6)), Ok(()));
        assert_eq!(
            validate_swept_move(&open, (0, 0), (MAX_SWEPT_MOVE_STEPS as u8, 0)),
            Ok(())
        );
        assert_eq!(
            validate_swept_move(&open, (0, 0), (MAX_SWEPT_MOVE_STEPS as u8 + 1, 0)),
            Err(SweptMoveError::PathTooLong)
        );
        assert_eq!(
            validate_swept_move(&open, (0, 0), (40, 0)),
            Err(SweptMoveError::OutOfBounds)
        );
        assert_eq!(
            validate_swept_move(&open, (40, 0), (0, 0)),
            Err(SweptMoveError::OutOfBounds)
        );

        // Straight wall blocks tunneling from (0,2) to (4,2).
        let mut wall = vec![2u8; 6 * 6];
        wall[2 * 6 + 2] = 0; // (2,2) blocked
        let wall_map = crate::terrain::Terrain::from_walkable(2, 6, 6, wall);
        assert_eq!(
            validate_swept_move(&wall_map, (0, 2), (4, 2)),
            Err(SweptMoveError::ObstacleInPath)
        );
        assert_eq!(
            validate_swept_move(&wall_map, (2, 2), (3, 2)),
            Err(SweptMoveError::StartBlocked)
        );
        assert_eq!(
            validate_swept_move(&wall_map, (1, 2), (2, 2)),
            Err(SweptMoveError::DestinationBlocked)
        );

        // Diagonal corner clipping: single corner blocked must fail.
        let mut one_corner = vec![2u8; 4 * 4];
        one_corner[0 * 4 + 1] = 0; // (1,0) blocked
        let one_corner_map = crate::terrain::Terrain::from_walkable(3, 4, 4, one_corner);
        assert_eq!(
            validate_swept_move(&one_corner_map, (0, 0), (1, 1)),
            Err(SweptMoveError::DiagonalCornerBlocked)
        );

        // Both orthogonal corners blocked must also fail.
        let mut two_corners = vec![2u8; 4 * 4];
        two_corners[0 * 4 + 1] = 0; // (1,0)
        two_corners[1 * 4 + 0] = 0; // (0,1)
        let two_corner_map = crate::terrain::Terrain::from_walkable(4, 4, 4, two_corners);
        assert_eq!(
            validate_swept_move(&two_corner_map, (0, 0), (1, 1)),
            Err(SweptMoveError::DiagonalCornerBlocked)
        );
    }

    #[test]
    fn technical_test_dialogue_table_is_map_scoped_and_synthetic() {
        let table = DialogueTable::technical_test_dialogues();
        let masha = table.lookup(20_013_003, 11_000_153).unwrap();
        assert_eq!(masha.title, "Masha");
        assert_eq!(masha.origin, DialogueOrigin::SyntheticTechnicalTest);
        let rebirth = table.lookup(20_013_003, 11_001_738).unwrap();
        assert_eq!(rebirth.title, "Rebirth Test");
        assert_eq!(rebirth.origin, DialogueOrigin::SyntheticTechnicalTest);
        assert!(table.lookup(10_023_000, 11_000_153).is_none());
        assert!(table.lookup(10_023_000, 11_001_738).is_none());
        assert!(table.lookup(20_013_003, 90_000_000).is_none());
    }

    #[test]
    fn simulation_npc_event_lifecycle_and_session_reset() {
        let mut sim = Simulation::new();
        assert_eq!(sim.active_event(), None);
        assert_eq!(sim.completed_events(), 0);
        assert!(sim.begin_npc_event(11_001_738));
        assert_eq!(sim.active_event(), Some(11_001_738));
        assert!(!sim.begin_npc_event(11_000_153));
        assert!(!sim.finish_npc_event(11_000_153));
        assert_eq!(sim.active_event(), Some(11_001_738));
        assert!(sim.finish_npc_event(11_001_738));
        assert_eq!(sim.active_event(), None);
        assert_eq!(sim.completed_events(), 1);
        assert!(sim.begin_npc_event(11_000_153));
        sim.reset_session();
        assert_eq!(sim.active_event(), None);
        assert_eq!(sim.completed_events(), 0);
    }
}
