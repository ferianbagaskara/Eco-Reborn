//! Source-backed map-entry packets using 2017 EcoServerEmulator fields and the
//! current client's verified 0x01ff tail read order where the two differ.
//!
//! `bootstrap` serializes the actor and the server's initial status notifications.
//! It does not synthesize inventory items or map geometry. The prototype's store
//! keeps only character creation fields and position; the remaining values below
//! are explicit source defaults or the source's level-one race formulas.

use crate::protocol::make_packet as packet;
use crate::store::Character;
use std::io;

/// This single-player map session reserves the source allocator's first PC actor ID.
/// It is intentionally separate from the durable local character primary key.
// TODO: one player per map view; replace with a shared actor registry before co-op/multiple players.
pub(crate) const PLAYER_ACTOR_ID: u32 = 16;

#[cfg(test)]
pub fn bootstrap(character: &Character) -> io::Result<Vec<Vec<u8>>> {
    bootstrap_with_state(character, 0, &[])
}

#[cfg(test)]
pub fn bootstrap_with_gold(character: &Character, gold: u64) -> io::Result<Vec<Vec<u8>>> {
    bootstrap_with_state(character, gold, &[])
}

pub fn bootstrap_with_state(
    character: &Character,
    gold: u64,
    items: &[crate::store::PersistedItem],
) -> io::Result<Vec<Vec<u8>>> {
    let stats = initial_stats(character.race)?;
    let actor = actor_packet(character, &stats, PLAYER_ACTOR_ID, gold);
    let mut packets = Vec::with_capacity(14 + items.len());

    // ChangeMap(01FD, MapMove=0) startup notifications, in source order.
    packets.push(packet(0x1f72, &[0])); // ShowTinyIcon default
    packets.push(packet(0x026a, &0u64.to_be_bytes())); // DailyDungeonCleared default
    packets.push(move_speed(PLAYER_ACTOR_ID, 10)); // lock until client requests movement
    let mut mode = Vec::with_capacity(12);
    put_u32(&mut mode, PLAYER_ACTOR_ID);
    put_u32(&mut mode, 2);
    put_u32(&mut mode, 0);
    packets.push(packet(0x0fa7, &mode));
    packets.push(packet(0x1a5f, &0u32.to_be_bytes())); // RightClickSettings.ALLOW_ALL

    for item in items {
        packets.push(item_info(
            item.instance_slot,
            item.item_id,
            item.container,
            item.count,
        ));
    }
    // Source ItemInfoExt(2) is only the inventory-end marker, not a fabricated item.
    packets.push(packet(0x0203, &[0x02, 0x00]));
    packets.push(actor);
    packets.push(vital_packet(0x0221, PLAYER_ACTOR_ID, &stats));
    packets.push(vital_packet(0x021c, PLAYER_ACTOR_ID, &stats));

    let mut buffs = vec![0; 52];
    buffs[..4].copy_from_slice(&PLAYER_ACTOR_ID.to_be_bytes());
    packets.push(packet(0x157c, &buffs));
    packets.push(detailed_status_one(&stats));
    packets.push(detailed_status_two());
    packets.push(elements());
    packets.push(capacity());
    packets.push(packet(
        0x1b67,
        &[PLAYER_ACTOR_ID.to_be_bytes(), 0u32.to_be_bytes()].concat(),
    ));
    Ok(packets)
}

/// Source-based candidate map-load speed response: actor ID and speed 420.
/// tarathep SagaECO initializes ActorPC.Speed to 420; this is not proven universal
/// across the target's protocol version. The upstream 13C7 FinishMapMove handler
/// itself is a no-op; dispatch decides when this response is appropriate.
pub fn loaded(actor_id: u32) -> Vec<Vec<u8>> {
    vec![move_speed(actor_id, 420)]
}

/// SagaECO SSMG_SKILL_CHANGE_BATTLE_STATUS (0FA6) echo for a 0FA5 stance toggle.
pub fn battle_status(actor_id: u32, status: u8) -> Vec<u8> {
    let mut data = actor_id.to_be_bytes().to_vec();
    data.push(status);
    packet(0x0fa6, &data)
}

/// SagaECO SSMG_CHAT_MOTION (121C) echo for a 121B emote request.
pub fn motion(actor_id: u32, motion: u16, looping: u8) -> Vec<u8> {
    let mut data = actor_id.to_be_bytes().to_vec();
    put_u16(&mut data, motion);
    data.extend_from_slice(&[looping, 0]);
    packet(0x121c, &data)
}

/// SagaECO SSMG_CHAT_PUBLIC (03E9): a chat line from an actor; the text is NUL-terminated.
pub fn chat(actor_id: u32, text: &str) -> Vec<u8> {
    let mut data = actor_id.to_be_bytes().to_vec();
    put_tstr(&mut data, text);
    packet(0x03e9, &data)
}

/// System text in the chat log: SagaECO SendSystemMessage uses actor ID 0xFFFFFFFF.
pub fn system_message(text: &str) -> Vec<u8> {
    chat(u32::MAX, text)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ACTOR_MOVE` (`0x11f9`, verified at
/// `0x82d854`): `actor_id`, world X/Y (`i16 BE`), direction (`u16 BE`),
/// `move_type` (`u16 BE`: `1` = walk, `14` = warp).
pub fn actor_move(
    actor_id: u32,
    world_x: i16,
    world_y: i16,
    direction: u16,
    move_type: u16,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(12);
    put_u32(&mut data, actor_id);
    data.extend_from_slice(&world_x.to_be_bytes());
    data.extend_from_slice(&world_y.to_be_bytes());
    put_u16(&mut data, direction);
    put_u16(&mut data, move_type);
    packet(0x11f9, &data)
}

/// SagaECO SSMG_ACTOR_MOVE (11F9) with MoveType.WARP (14): instant move within the map.
pub fn teleport(actor_id: u32, world_x: i16, world_y: i16, direction: u16) -> Vec<u8> {
    actor_move(actor_id, world_x, world_y, direction, 14)
}

/// Inverse of `protocol.rs::move_player`'s `PosX16to8`/`PosY16to8` tile mapping.
pub fn tile_to_world(tile_x: u8, tile_y: u8, width: u16, height: u16) -> (i16, i16) {
    let world_x = (i32::from(tile_x) - i32::from(width) / 2) * 100 + 50;
    let world_y = -(i32::from(tile_y) - i32::from(height) / 2) * 100 - 50;
    (world_x as i16, world_y as i16)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ACTOR_MOB_APPEAR` (`0x1220`, verified at
/// `0x82df6f`): 29-byte payload (`u32 actor_id`, `u32 mob_id`, `u8 x`, `u8 y`,
/// `u16 speed`, `u8 dir`, `u64 hp`, `u64 max_hp`).
#[allow(clippy::too_many_arguments)]
pub fn mob_appear(
    actor_id: u32,
    mob_id: u32,
    x: u8,
    y: u8,
    speed: u16,
    direction: u8,
    hp: u64,
    max_hp: u64,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(29);
    put_u32(&mut data, actor_id);
    put_u32(&mut data, mob_id);
    data.push(x);
    data.push(y);
    put_u16(&mut data, speed);
    data.push(direction);
    put_u64(&mut data, hp);
    put_u64(&mut data, max_hp);
    packet(0x1220, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ACTOR_MOB_DELETE` (`0x1225`, verified at
/// `0x82e0a7`): `u32 actor_id`.
pub fn mob_delete(actor_id: u32) -> Vec<u8> {
    packet(0x1225, &actor_id.to_be_bytes())
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_SKILL_ATTACK_RESULT` (`0x0fa1`, verified at
/// `0x82cf3a`): 45-byte payload (`u32 attacker_id`, `u32 target_id`,
/// `u8 attack_type`, `u64 hp_dmg`, `u64 mp_dmg`, `u64 sp_dmg`,
/// `u32 attack_flag`, `u32 delay`, `u32 delay_unk`).
pub fn attack_result(
    attacker_id: u32,
    target_id: u32,
    attack_type: u8,
    hp_dmg: u64,
    attack_flag: u32,
    delay_ms: u32,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(45);
    put_u32(&mut data, attacker_id);
    put_u32(&mut data, target_id);
    data.push(attack_type);
    put_u64(&mut data, hp_dmg);
    put_u64(&mut data, 0); // mp_dmg
    put_u64(&mut data, 0); // sp_dmg
    put_u32(&mut data, attack_flag);
    put_u32(&mut data, delay_ms);
    put_u32(&mut data, delay_ms);
    packet(0x0fa1, &data)
}

/// Current player vitals (`0x021c`), matching `vital_packet` (`count=3`,
/// `hp/mp/sp` as `u64 BE`, `ep` as `u32 BE`).
pub fn player_vitals(actor_id: u32, hp: u32, mp: u32, sp: u32, ep: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(33);
    put_u32(&mut data, actor_id);
    data.push(3);
    put_u64(&mut data, u64::from(hp));
    put_u64(&mut data, u64::from(mp));
    put_u64(&mut data, u64::from(sp));
    put_u32(&mut data, ep);
    packet(0x021c, &data)
}

/// Derived level-1 default vitals for initializing `Simulation` when no
/// `character_novice_status` row is persisted yet.
pub fn initial_vitals(race: u8) -> io::Result<crate::sim::Vitals> {
    let stats = initial_stats(race)?;
    Ok(crate::sim::Vitals {
        hp: stats.max_hp,
        max_hp: stats.max_hp,
        mp: stats.max_mp,
        max_mp: stats.max_mp,
        sp: stats.max_sp,
        max_sp: stats.max_sp,
    })
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ITEM_ACTOR_APPEAR` (`0x07d5`, verified at
/// `0x829c6b`): ground drop actor.
pub fn item_drop_appear(
    drop_actor_id: u32,
    item_id: u32,
    x: u8,
    y: u8,
    count: u16,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(31);
    put_u32(&mut data, drop_actor_id);
    put_u32(&mut data, item_id);
    data.push(x);
    data.push(y);
    put_u16(&mut data, count);
    put_u32(&mut data, 0); // pict_id
    put_u32(&mut data, 0); // unk1
    data.push(1); // identified
    put_tstr(&mut data, ""); // comment
    put_u32(&mut data, 0); // unk2
    data.push(0); // unk3
    packet(0x07d5, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `ItemData` payload parsed by `0x87a640` (exact 211 bytes).
fn encode_item_data(instance_slot: u32, item_id: u32, container: u8, count: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(211);
    put_u32(&mut data, instance_slot);
    put_u32(&mut data, item_id);
    put_u32(&mut data, 0); // pict_id
    data.push(container);
    put_u32(&mut data, 0); // [esi+0x1c] unknown / flags
    put_u32(&mut data, 1); // [esi+0x20] identified (bit 0 checked at 0x8ca0ba/0x8ce2fe/0x7d6fee)
    put_u16(&mut data, 0); // durability
    put_u16(&mut data, 0); // max_durability
    put_u16(&mut data, 0); // refine
    put_u16(&mut data, 0); // current_slots
    for _ in 0..10 {
        put_u32(&mut data, 0); // card slots
    }
    data.push(0); // dye
    put_u16(&mut data, count);
    put_u64(&mut data, 0); // price
    put_u16(&mut data, 0); // shop_count
    for _ in 0..31 {
        put_u16(&mut data, 0); // stat bonuses
    }
    for _ in 0..18 {
        put_u16(&mut data, 0); // element/status fields
    }
    put_u64(&mut data, 0);
    put_u16(&mut data, 0);
    put_u64(&mut data, 0);
    put_u16(&mut data, 0);
    put_u16(&mut data, 0); // name_len
    data.push(0); // empty byte-array length prefix (0x40e2ca)
    data.push(0);
    put_u32(&mut data, 0); // rental_time
    data.push(0); // is_rental
    data.push(0);
    data.push(0);
    debug_assert_eq!(data.len(), 211);
    data
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ITEM_INFO` (`0x0203`, verified at
/// `0x823cf0` -> `0x859920`): `type=0`, `len=211`, followed by `ItemData`.
pub fn item_info(instance_slot: u32, item_id: u32, container: u8, count: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(213);
    data.push(0x00);
    data.push(211);
    data.extend_from_slice(&encode_item_data(instance_slot, item_id, container, count));
    packet(0x0203, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ITEM_ADD` (`0x09d4`, verified at
/// `0x82ab41` -> `0x859550`): `len=211`, followed by `ItemData`.
pub fn item_add(instance_slot: u32, item_id: u32, container: u8, count: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(212);
    data.push(211);
    data.extend_from_slice(&encode_item_data(instance_slot, item_id, container, count));
    packet(0x09d4, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ITEM_COUNT_UPDATE` (`0x09cf`, verified at
/// `0x82a9e5` -> `0x85b140`): `u32 instance_slot`, `u16 count`.
pub fn item_count_update(instance_slot: u32, count: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(6);
    put_u32(&mut data, instance_slot);
    put_u16(&mut data, count);
    packet(0x09cf, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_ITEM_ACTOR_DISAPPEAR` (`0x07df`, verified at
/// `0x829efb`): `u32 drop_actor_id`, `u8 effect` (`1`=picked up),
/// `u32 picker_actor_id`.
pub fn item_drop_disappear(drop_actor_id: u32, effect: u8, picker_actor_id: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(9);
    put_u32(&mut data, drop_actor_id);
    data.push(effect);
    put_u32(&mut data, picker_actor_id);
    packet(0x07df, &data)
}

/// SagaECO SSMG_LOGOUT (0020), echoing the client's 001F result byte.
/// SagaECO SSMG_PLAYER_STATS_PRE_CALC (0259): derived stats for the status window's
/// proposed attribute values (request 0258).
pub fn stats_pre_calc(derived: &crate::stats::DerivedStats) -> Vec<u8> {
    packet(0x0259, &crate::stats::stats_pre_calc_payload(derived))
}

/// SagaECO SSMG_PLAYER_LEVEL (023A): base/job levels and unspent status/skill points.
pub fn player_level(level: u8, job_level: u8, bonus_points: u16, skill_points: u16) -> Vec<u8> {
    let mut data = vec![level, job_level, 0, 0, 0]; // 2nd jobs (X/T) and joint job unused
    put_u16(&mut data, bonus_points);
    put_u16(&mut data, skill_points);
    put_u16(&mut data, 0);
    put_u16(&mut data, 0);
    packet(0x023a, &data)
}

/// SagaECO SSMG_PLAYER_JOB (0244): job ID; the joint-job field stays 0 without one.
pub fn player_job(job: u32) -> Vec<u8> {
    let mut data = job.to_be_bytes().to_vec();
    data.extend_from_slice(&0u32.to_be_bytes());
    packet(0x0244, &data)
}

/// SagaECO SSMG_PLAYER_EXP (0235), Saga10+ layout: bar fill, WRP, e-coin, raw EXP values.
pub fn player_exp(exp_fill: u32, job_exp_fill: u32, exp: u64, job_exp: u64) -> Vec<u8> {
    let mut data = exp_fill.to_be_bytes().to_vec();
    data.extend_from_slice(&job_exp_fill.to_be_bytes());
    data.extend_from_slice(&0i32.to_be_bytes()); // WRP
    data.extend_from_slice(&0u32.to_be_bytes()); // e-coin
    put_u64(&mut data, exp);
    put_u64(&mut data, job_exp);
    packet(0x0235, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_PLAYER_GOLD_UPDATE` (`0x09ec`, verified at
/// `0x82bfb3` -> `0x40e217` -> `0x85e240`): carried gold as `u64 BE`.
pub fn player_gold(gold: u64) -> Vec<u8> {
    packet(0x09ec, &gold.to_be_bytes())
}

pub fn logout(result: u8) -> Vec<u8> {
    packet(0x0020, &[result])
}

/// 2017 `eco.exe` v1.239.0.1 NPC dialogue sequence verified from read-only
/// disassembly (`0x8260fa..0x8263ad`, `0x82730e..0x82737a`): open the event
/// (`0x05dc`), acknowledge `0x05e6` (`0x05e7`, clearing pending lock
/// `0x902df70` at `0x85f2d0` so subsequent NPC clicks are sent), set current
/// event (`0x05e8`), reset the message buffer (`0x03f7`, 0 bytes), append one
/// `0x03f8` message per line (`u32 event_id`, `u16 num=1`, UTF-8 `tstr` line
/// `<= 251` bytes, `u16 motion`, UTF-8 `tstr` title `<= 47` bytes, `u32 extra=0`),
/// flush the buffer (`0x03fa`, 0 bytes), then end the event (`0x05dd`, 0 bytes).
pub fn npc_dialogue(
    event_id: u32,
    title: &str,
    lines: &[&str],
    motion: u16,
) -> io::Result<Vec<Vec<u8>>> {
    if lines.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue requires at least one line",
        ));
    }
    if title.bytes().any(|b| b == 0) || title.len() > 47 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue title must be <= 47 bytes without NUL",
        ));
    }
    let mut current = event_id.to_be_bytes().to_vec();
    current.extend_from_slice(&[0; 4]);
    let mut packets = Vec::with_capacity(lines.len() + 6);
    packets.push(packet(0x05dc, &[]));
    packets.push(packet(0x05e7, &current));
    packets.push(packet(0x05e8, &current));
    packets.push(packet(0x03f7, &[]));
    for line in lines {
        if line.bytes().any(|b| b == 0) || line.len() > 251 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "NPC dialogue line must be <= 251 bytes without NUL",
            ));
        }
        let mut message = event_id.to_be_bytes().to_vec();
        put_u16(&mut message, 1);
        put_tstr(&mut message, line);
        put_u16(&mut message, motion);
        put_tstr(&mut message, title);
        put_u32(&mut message, 0);
        packets.push(packet(0x03f8, &message));
    }
    packets.push(packet(0x03fa, &[]));
    packets.push(packet(0x05dd, &[]));
    Ok(packets)
}

/// SagaECO's reply for an event with no loaded script: open the event, show one
/// NPC message with the talk motion (131), then close the message and event.
// TODO: every NPC and portal event without a loaded entry gets this notice until event content is ported.
pub fn event_unavailable(event_id: u32) -> Vec<Vec<u8>> {
    npc_dialogue(event_id, "", &["This isn't available offline yet."], 131)
        .expect("static unavailable notice fits tstr")
}

/// 2017 `eco.exe` v1.239.0.1 NPC dialogue + choice menu (`0x05f6`, verified at
/// `0x8279f0` -> `0x820fb0`). Deliberately omits `0x05dd` so the event stays
/// open until the client replies with `C>S 0x05f7` (`u8`: `result_indices[i] + 1`
/// for the clicked option, or `0` on cancel/timeout).
pub fn npc_dialogue_with_select(
    event_id: u32,
    title: &str,
    lines: &[&str],
    motion: u16,
    select_title: &str,
    options: &[&str],
    can_cancel: bool,
) -> io::Result<Vec<Vec<u8>>> {
    if lines.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue requires at least one line",
        ));
    }
    if title.bytes().any(|b| b == 0) || title.len() > 47 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue title must be <= 47 bytes without NUL",
        ));
    }
    if select_title.bytes().any(|b| b == 0) || select_title.len() > 255 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC select title must be <= 255 bytes without NUL",
        ));
    }
    if options.is_empty() || options.len() > 64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC select requires 1..=64 options",
        ));
    }
    let mut current = event_id.to_be_bytes().to_vec();
    current.extend_from_slice(&[0; 4]);
    let mut packets = Vec::with_capacity(lines.len() + 6);
    packets.push(packet(0x05dc, &[]));
    packets.push(packet(0x05e7, &current));
    packets.push(packet(0x05e8, &current));
    packets.push(packet(0x03f7, &[]));
    for line in lines {
        if line.bytes().any(|b| b == 0) || line.len() > 251 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "NPC dialogue line must be <= 251 bytes without NUL",
            ));
        }
        let mut message = event_id.to_be_bytes().to_vec();
        put_u16(&mut message, 1);
        put_tstr(&mut message, line);
        put_u16(&mut message, motion);
        put_tstr(&mut message, title);
        put_u32(&mut message, 0);
        packets.push(packet(0x03f8, &message));
    }
    packets.push(packet(0x03fa, &[]));

    // 0x05f6: title(tstr), result_indices(raw len-prefixed bytes 0..N),
    // options(tstr_arr via 0x40e784, each <= 95 bytes), confirm(tstr),
    // can_cancel(u8), timeout_secs(u32 BE).
    let mut select = Vec::with_capacity(64);
    put_tstr(&mut select, select_title);
    select.push(options.len() as u8);
    for i in 0..options.len() {
        select.push(i as u8);
    }
    select.push(options.len() as u8);
    for option in options {
        let bytes = option.as_bytes();
        if bytes.iter().any(|b| *b == 0) || bytes.len() > 95 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "NPC select option must be <= 95 bytes without NUL",
            ));
        }
        select.push(bytes.len() as u8);
        select.extend_from_slice(bytes);
    }
    put_tstr(&mut select, "");
    select.push(u8::from(can_cancel));
    put_u32(&mut select, 0);
    packets.push(packet(0x05f6, &select));
    Ok(packets)
}

/// Sends follow-up NPC dialogue lines and closes an already-open choice-menu
/// event (`0x03f7`, `0x03f8`..., `0x03fa`, `0x05dd`).
pub fn npc_dialogue_followup_and_close(
    event_id: u32,
    title: &str,
    lines: &[&str],
    motion: u16,
) -> io::Result<Vec<Vec<u8>>> {
    if lines.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue requires at least one line",
        ));
    }
    if title.bytes().any(|b| b == 0) || title.len() > 47 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NPC dialogue title must be <= 47 bytes without NUL",
        ));
    }
    let mut packets = Vec::with_capacity(lines.len() + 3);
    packets.push(packet(0x03f7, &[]));
    for line in lines {
        if line.bytes().any(|b| b == 0) || line.len() > 251 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "NPC dialogue line must be <= 251 bytes without NUL",
            ));
        }
        let mut message = event_id.to_be_bytes().to_vec();
        put_u16(&mut message, 1);
        put_tstr(&mut message, line);
        put_u16(&mut message, motion);
        put_tstr(&mut message, title);
        put_u32(&mut message, 0);
        packets.push(packet(0x03f8, &message));
    }
    packets.push(packet(0x03fa, &[]));
    packets.push(packet(0x05dd, &[]));
    Ok(packets)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_QUEST_ACTIVATE` (`0x1969`, verified at
/// `0x831e74` -> `0x865a50`).
#[allow(clippy::too_many_arguments)]
pub fn quest_activate(
    quest_id: u32,
    map_ids: [u32; 3],
    quest_type: u8,
    npc_ids: [u32; 3],
    object_ids: [u32; 3],
    target_counts: [u32; 3],
    time_limit: u32,
    exp: u64,
    jexp: u64,
    gold: u32,
) -> Vec<u8> {
    let mut data = Vec::with_capacity(81);
    put_u32(&mut data, quest_id);
    put_u32_array(&mut data, &map_ids);
    data.push(quest_type);
    put_u32_array(&mut data, &npc_ids);
    put_u32_array(&mut data, &object_ids);
    put_u32_array(&mut data, &target_counts);
    put_u32(&mut data, time_limit);
    put_u64(&mut data, exp);
    put_u64(&mut data, jexp);
    put_u32(&mut data, gold);
    packet(0x1969, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_QUEST_COUNT_UPDATE` (`0x1973`, verified at
/// `0x8320eb` -> `0x865b90`).
pub fn quest_count_update(counts: [u32; 3]) -> Vec<u8> {
    let mut data = Vec::with_capacity(13);
    put_u32_array(&mut data, &counts);
    packet(0x1973, &data)
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_QUEST_STATUS_UPDATE` (`0x1987`, verified at
/// `0x832259` -> `0x865bf0`): `1`=Open, `2`=Completed, `3`=Failed.
pub fn quest_status_update(status: u8) -> Vec<u8> {
    packet(0x1987, &[status])
}

/// 2017 `eco.exe` v1.239.0.1 `SSMG_QUEST_DELETE` (`0x198c`, verified at
/// `0x8322a2` -> `0x865920`).
pub fn quest_delete() -> Vec<u8> {
    packet(0x198c, &[])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct InitialStats {
    str_: u16,
    dex: u16,
    int: u16,
    vit: u16,
    agi: u16,
    mag: u16,
    max_hp: u32,
    max_mp: u32,
    max_sp: u32,
    max_ep: u32,
}

fn initial_stats(race: u8) -> io::Result<InitialStats> {
    let (str_, dex, int, vit, agi, mag) = match race {
        0 => (8, 3, 3, 10, 4, 3), // Emil
        1 => (6, 3, 6, 4, 2, 10), // Titania
        2 => (10, 5, 1, 1, 5, 8), // Dominion
        3 => (5, 5, 5, 5, 5, 5),  // DEM
        _ => return Err(invalid("unknown race in map bootstrap")),
    };
    // Level 1 novice, no skill/equipment bonuses: SagaECO StatusFactory via stats.rs.
    let derived = crate::stats::derive(&crate::stats::CharacterBasics {
        race,
        level: 1,
        job_level: 1,
        job: 0,
        base: crate::stats::BaseStats {
            str_,
            dex,
            int,
            vit,
            agi,
            mag,
        },
    });
    Ok(InitialStats {
        str_,
        dex,
        int,
        vit,
        agi,
        mag,
        max_hp: derived.max_hp,
        max_mp: derived.max_mp,
        max_sp: derived.max_sp,
        max_ep: derived.max_ep,
    })
}

/// Equipment image IDs (client item tables, third column) of the SagaLogin.xml starter
/// clothes, in CharaEquipment slot order: head, head acc., face, face acc., chest acc.,
/// top, bottom, back, right, left, shoes, socks, pet, effect.
// TODO: appearance only until the inventory system sends real equipped items (phase 0).
pub(crate) fn starter_appearance(race: u8, sex: u8) -> [u32; 14] {
    // (face accessory, top, bottom, shoes); sex 0 = male, 1 = female.
    let (face_acce, top, bottom, shoes) = match (race, sex) {
        (0, 0) => (0, 50000000, 50010300, 50060150), // Emil: smock, monpe, black sandals
        (0, _) => (0, 50000000, 50010300, 50060100),
        (1, 0) => (0, 50000100, 50010400, 50060150), // Titania: replica frill, trousers
        (1, _) => (0, 50001300, 50012360, 50060100),
        (2, 0) => (0, 50002700, 50010200, 50060150), // Dominion: tank top
        (2, _) => (0, 50001454, 50010100, 50060100),
        _ => (50111700, 50000950, 50068550, 50060350), // DEM jacket set
    };
    let mut slots = [0; 14];
    slots[3] = face_acce;
    slots[5] = top;
    slots[6] = bottom;
    slots[10] = shoes;
    slots
}

fn actor_packet(character: &Character, stats: &InitialStats, actor_id: u32, gold: u64) -> Vec<u8> {
    let mut data = Vec::with_capacity(320);
    // CharaInfo fields follow MapServer/Packets/CharaInfo.cs; the 0x01ff tail
    // below follows the current client's reader where its order differs.
    // ServerCharaID identifies this map-session actor; CharaID remains durable.
    put_u32(&mut data, actor_id);
    put_u32(&mut data, character.id);
    put_u32(&mut data, 1); // Unk1
    data.push(0); // Unk
    put_tstr(&mut data, &character.name);
    data.push(character.race);
    data.push(0); // Form
    data.push(character.sex);
    put_u16(&mut data, character.hair);
    data.push(character.hair_color);
    put_u16(&mut data, 255); // Wig
    data.push(255); // Extra
    put_u16(&mut data, character.face);
    data.extend_from_slice(&[0, 0, 0, 0]); // RebirthLv, Ex, Wing, WingColor
    put_u32(&mut data, character.map_id);
    data.extend_from_slice(&[character.x, character.y, character.direction]);
    put_u32(&mut data, stats.max_hp); // HP starts at MaxHP on intended new-character path
    put_u32(&mut data, stats.max_hp);
    put_u32(&mut data, stats.max_mp);
    put_u32(&mut data, stats.max_mp);
    put_u32(&mut data, stats.max_sp);
    put_u32(&mut data, stats.max_sp);
    put_u32(&mut data, stats.max_ep);
    put_u32(&mut data, stats.max_ep);
    put_u16(&mut data, 9); // Unknown1
    put_u16_array(
        &mut data,
        &[
            stats.str_, stats.dex, stats.int, stats.vit, stats.agi, stats.mag, 0, 0,
        ],
    );
    put_u16_array(&mut data, &[0; 20]); // Unknown2
    put_u16_array(&mut data, &[]); // Unknown3
    put_u16_array(&mut data, &[]); // Unknown4
    put_u32(&mut data, u32::MAX); // HyouiTarget
    data.push(255); // HyouiPart
    put_u64(&mut data, gold); // Gold
    put_u64(&mut data, 0); // Unknown6
    data.push(0); // Unknown7
    put_u32_array(
        &mut data,
        &starter_appearance(character.race, character.sex),
    );
    put_u16_array(&mut data, &[0; 3]); // LeftHandMotion
    put_u16_array(&mut data, &[0; 3]); // RightHandMotion
    put_u16_array(&mut data, &[0; 3]); // RidingMotion
    put_u32(&mut data, 0); // RidePetID
    data.push(0); // RidePetColor
    put_u32(&mut data, 0); // Range
    put_u32(&mut data, 0); // Unknown8
    put_u32(&mut data, 2); // Mode1, matching the preceding CharaModeChange packet
    put_u32(&mut data, 0); // Mode2
                           // The current client's 0x01ff Mode2 reader consumes Unknown9 and Guest as
                           // bytes, then the two u32s, then an anonymous byte (observed at 0x8239fb..0x823ad2).
    data.extend_from_slice(&[0, 0]); // Unknown9, Guest
    put_u32(&mut data, 0); // Unknown10
    put_u32(&mut data, 1); // Unknown11
    data.push(0); // Anonymous byte; semantics remain unknown
    put_u32(&mut data, 0x0d); // Unknown13
    put_u16(&mut data, 0); // ShowTinyIcon
    put_u64(&mut data, 0); // DailyDungeonCleared
    put_u32_array(&mut data, &[0; 4]); // Unknown_
    packet(0x01ff, &data)
}

fn vital_packet(opcode: u16, character_id: u32, stats: &InitialStats) -> Vec<u8> {
    let mut data = Vec::with_capacity(33);
    put_u32(&mut data, character_id);
    data.push(3);
    // Fresh characters start at their source-derived maxima. The upstream 021C
    // builder also uses MaxEp for its last field rather than current Ep.
    put_u64(&mut data, stats.max_hp as u64);
    put_u64(&mut data, stats.max_mp as u64);
    put_u64(&mut data, stats.max_sp as u64);
    put_u32(&mut data, stats.max_ep);
    packet(opcode, &data)
}

fn move_speed(character_id: u32, speed: u16) -> Vec<u8> {
    let mut data = Vec::with_capacity(6);
    put_u32(&mut data, character_id);
    put_u16(&mut data, speed);
    packet(0x1239, &data)
}

fn detailed_status_one(stats: &InitialStats) -> Vec<u8> {
    let mut data = Vec::with_capacity(51);
    let base = [
        stats.str_, stats.dex, stats.int, stats.vit, stats.agi, stats.mag, 0, 0,
    ];
    put_u16_array(&mut data, &base);
    put_u16_array(&mut data, &[0; 8]); // ReviseStatus
    put_u16_array(&mut data, &[0; 8]); // BounusStatus
    packet(0x0212, &data)
}

fn detailed_status_two() -> Vec<u8> {
    let mut data = Vec::with_capacity(39);
    data.push(0x13);
    put_u16(&mut data, 410);
    for _ in 0..18 {
        put_u16(&mut data, 0);
    }
    packet(0x0217, &data)
}

fn elements() -> Vec<u8> {
    let mut data = vec![0; 30];
    data[0] = 7;
    data[15] = 7;
    packet(0x0223, &data)
}

fn capacity() -> Vec<u8> {
    let mut data = Vec::with_capacity(16);
    put_u32(&mut data, 0);
    put_u32(&mut data, 0);
    put_u32(&mut data, 2670);
    put_u32(&mut data, 7110);
    packet(0x0230, &data)
}

fn put_tstr(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    out.push((bytes.len() + 1) as u8);
    out.extend_from_slice(bytes);
    out.push(0);
}

fn put_u16_array(out: &mut Vec<u8>, values: &[u16]) {
    out.push(values.len() as u8);
    for value in values {
        put_u16(out, *value);
    }
}

fn put_u32_array(out: &mut Vec<u8>, values: &[u32]) {
    out.push(values.len() as u8);
    for value in values {
        put_u32(out, *value);
    }
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct PacketCursor<'a> {
        bytes: &'a [u8],
        offset: usize,
    }

    impl PacketCursor<'_> {
        fn take(&mut self, len: usize) -> &[u8] {
            let start = self.offset;
            self.offset += len;
            &self.bytes[start..self.offset]
        }

        fn u8(&mut self) -> u8 {
            self.take(1)[0]
        }

        fn u16(&mut self) -> u16 {
            u16::from_be_bytes(self.take(2).try_into().unwrap())
        }

        fn u32(&mut self) -> u32 {
            u32::from_be_bytes(self.take(4).try_into().unwrap())
        }

        fn u64(&mut self) -> u64 {
            u64::from_be_bytes(self.take(8).try_into().unwrap())
        }

        fn skip_u16_array(&mut self) {
            let count = self.u8() as usize;
            self.take(count * 2);
        }

        fn skip_u32_array(&mut self) {
            let count = self.u8() as usize;
            self.take(count * 4);
        }

        fn skip_u8_array(&mut self) {
            let count = self.u8() as usize;
            self.take(count);
        }

        fn skip_actor_prefix(&mut self) {
            self.take(12); // ServerCharaID, CharaID, Unk1
            self.take(1); // Unk
            let name_len = self.u8() as usize; // TSTR length includes NUL
            self.take(name_len);
            self.take(3); // Race, Form, Sex
            self.take(2); // Hair
            self.take(1); // HairColor
            self.take(2); // Wig
            self.take(1); // Extra
            self.take(2); // Face
            self.take(4); // RebirthLv, Ex, Wing, WingColor
            self.take(4); // MapID
            self.take(3); // X, Y, Dir
            self.take(8 * 4); // Current/max HP, MP, SP, EP
            self.take(2); // Unknown1
            for _ in 0..3 {
                self.skip_u16_array();
            }
            self.skip_u8_array(); // Fourth variable array uses the native byte-array reader
            self.take(4); // HyouiTarget
            self.take(1); // HyouiPart
            self.take(8); // Gold
            self.take(8); // Unknown6
            self.take(1); // Unknown7
            self.skip_u32_array(); // Equipment
            for _ in 0..3 {
                self.skip_u16_array(); // Left/right/riding motion
            }
            self.take(4); // RidePetID
            self.take(1); // RidePetColor
            self.take(16); // Range, Unknown8, Mode1, Mode2
        }
    }

    fn character(race: u8) -> Character {
        Character {
            id: 0x0102_0304,
            account_id: 1,
            slot: 0,
            name: "miao".into(),
            race,
            sex: 1,
            hair: 0x1234,
            hair_color: 51,
            face: 3,
            map_id: 20_013_003,
            x: 100,
            y: 101,
            direction: 2,
        }
    }

    #[test]
    fn actor_packet_uses_source_field_order_counts_and_endianness() {
        let actor = actor_packet(
            &character(0),
            &initial_stats(0).unwrap(),
            PLAYER_ACTOR_ID,
            0,
        );
        assert_eq!(u16::from_be_bytes([actor[2], actor[3]]), 0x01ff);
        assert_eq!(&actor[4..8], &PLAYER_ACTOR_ID.to_be_bytes()); // ServerCharaID
        assert_eq!(&actor[8..12], &0x0102_0304u32.to_be_bytes()); // CharaID
        assert_eq!(&actor[12..16], &1u32.to_be_bytes());
        assert_eq!(actor[16], 0); // Unk
        assert_eq!(&actor[17..23], &[5, b'm', b'i', b'a', b'o', 0]); // TSTR
                                                                     // Race appearance and source array count prefixes follow Name in CharaInfo order.
        assert_eq!(
            &actor[23..34],
            &[0, 0, 1, 0x12, 0x34, 51, 0, 255, 255, 0, 3]
        );
        assert_eq!(actor[79], 8); // Status array count
        assert_eq!(actor[96], 20); // Unknown2 array count
        assert_eq!(*actor.last().unwrap(), 0); // final byte of Unknown_ array
        assert_eq!(actor.len(), 302);
        assert_eq!(&actor[252..256], &2u32.to_be_bytes()); // Mode1
        assert_eq!(&actor[256..260], &0u32.to_be_bytes()); // Mode2
        assert_eq!(
            &actor[80..96],
            &[0, 8, 0, 3, 0, 3, 0, 10, 0, 4, 0, 3, 0, 0, 0, 0]
        );
    }

    #[test]
    fn actor_packet_tail_matches_native_client_mode2_reader_order() {
        for name in ["x", "longer-name"] {
            let mut actor_character = character(0);
            actor_character.name = name.into();
            let actor = actor_packet(
                &actor_character,
                &initial_stats(0).unwrap(),
                PLAYER_ACTOR_ID,
                0,
            );
            let mut cursor = PacketCursor {
                bytes: &actor[4..], // skip packet length and opcode
                offset: 0,
            };
            cursor.skip_actor_prefix();

            let unknown9 = cursor.u8();
            let guest = cursor.u8();
            let unknown10 = cursor.u32();
            let unknown11 = cursor.u32();
            let anonymous_byte = cursor.u8();
            let unknown13 = cursor.u32();
            let show_tiny_icon = cursor.u16();
            let daily_dungeon_cleared = cursor.u64();
            let unknown_count = cursor.u8() as usize;
            let unknown_values = (0..unknown_count).map(|_| cursor.u32()).collect::<Vec<_>>();

            assert_eq!((unknown9, guest), (0, 0));
            assert_eq!(unknown10, 0);
            assert_eq!(unknown11, 1);
            assert_eq!(anonymous_byte, 0);
            assert_eq!(unknown13, 13);
            assert_eq!(show_tiny_icon, 0);
            assert_eq!(daily_dungeon_cleared, 0);
            assert_eq!(unknown_values, [0; 4]);
            assert_eq!(cursor.offset, cursor.bytes.len());
        }
    }

    #[test]
    fn bootstrap_separates_session_actor_id_from_saved_character_id() {
        let mut saved = character(0);
        saved.id = 1;
        let packets = bootstrap(&saved).unwrap();
        let payload = |opcode: u16| {
            packets
                .iter()
                .find(|packet| u16::from_be_bytes([packet[2], packet[3]]) == opcode)
                .unwrap()
        };
        assert_eq!(
            saved.id, 1,
            "wire identity must not mutate persisted identity"
        );
        assert_eq!(&payload(0x1239)[4..8], &16u32.to_be_bytes());
        assert_eq!(&payload(0x0fa7)[4..8], &16u32.to_be_bytes());
        let actor = payload(0x01ff);
        assert_eq!(&actor[4..8], &16u32.to_be_bytes());
        assert_eq!(&actor[8..12], &1u32.to_be_bytes());
        for opcode in [0x0221, 0x021c, 0x157c, 0x1b67] {
            assert_eq!(
                &payload(opcode)[4..8],
                &16u32.to_be_bytes(),
                "opcode {opcode:04x}"
            );
        }
    }

    #[test]
    fn bootstrap_emits_source_startup_sequence_and_initial_race_stats() {
        let packets = bootstrap(&character(0)).unwrap();
        let opcodes = packets
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect::<Vec<_>>();
        assert_eq!(
            opcodes,
            [
                0x1f72, 0x026a, 0x1239, 0x0fa7, 0x1a5f, 0x0203, 0x01ff, 0x0221, 0x021c, 0x157c,
                0x0212, 0x0217, 0x0223, 0x0230, 0x1b67
            ]
        );
        assert_eq!(&packets[2][4..], &[0, 0, 0, 16, 0, 10]);
        assert_eq!(&packets[3][8..12], &2u32.to_be_bytes());
        assert_eq!(&packets[3][12..16], &0u32.to_be_bytes());
        assert_eq!(&packets[6][252..260], &packets[3][8..16]);
        assert_eq!(&packets[7][9..17], &86u64.to_be_bytes());
        assert_eq!(&packets[7][17..25], &40u64.to_be_bytes()); // SagaECO CalcMaxMP, Emil
        assert_eq!(&packets[7][25..33], &34u64.to_be_bytes()); // CalcMaxSP
        assert_eq!(&packets[7][33..37], &30u32.to_be_bytes());
        assert_eq!(
            &packets[10][5..21],
            &packets[6][80..96],
            "01FF actor base stats and 0212 BaseStatus must agree"
        );
    }

    #[test]
    fn race_max_hp_values_follow_source_level_one_formula() {
        assert_eq!(initial_stats(0).unwrap().max_hp, 86);
        assert_eq!(initial_stats(1).unwrap().max_hp, 64);
        assert_eq!(initial_stats(2).unwrap().max_hp, 55);
        assert_eq!(initial_stats(3).unwrap().max_hp, 68);
        assert_eq!(
            initial_stats(4).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn interaction_replies_follow_source_layouts() {
        assert_eq!(battle_status(16, 1), packet(0x0fa6, &[0, 0, 0, 16, 1]));
        assert_eq!(
            motion(16, 0x0083, 1),
            packet(0x121c, &[0, 0, 0, 16, 0, 0x83, 1, 0])
        );
        assert_eq!(logout(0), packet(0x0020, &[0]));
    }

    #[test]
    fn chat_system_message_and_teleport_layouts() {
        assert_eq!(
            chat(16, "hi"),
            packet(0x03e9, &[0, 0, 0, 16, 3, b'h', b'i', 0])
        );
        assert_eq!(&system_message("x")[4..8], &[0xff; 4]);
        assert_eq!(
            teleport(16, 250, -1150, 90),
            packet(0x11f9, &[0, 0, 0, 16, 0, 250, 0xfb, 0x82, 0, 90, 0, 14])
        );
    }

    #[test]
    fn starter_clothes_fill_top_bottom_and_shoes() {
        let emil_female = starter_appearance(0, 1);
        assert_eq!(
            (emil_female[5], emil_female[6], emil_female[10]),
            (50000000, 50010300, 50060100)
        );
        assert_eq!(starter_appearance(3, 1)[3], 50111700, "DEM face accessory");
        assert_eq!(emil_female.iter().filter(|&&id| id != 0).count(), 3);
    }

    #[test]
    fn level_job_and_exp_layouts() {
        assert_eq!(
            player_level(1, 1, 3, 0),
            packet(0x023a, &[1, 1, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0])
        );
        assert_eq!(player_job(0), packet(0x0244, &[0; 8]));
        let exp = player_exp(0, 0, 0, 0);
        assert_eq!(u16::from_be_bytes([exp[2], exp[3]]), 0x0235);
        assert_eq!(exp.len(), 4 + 32);
    }

    #[test]
    fn unavailable_event_opens_shows_and_closes_one_message() {
        let replies = event_unavailable(11_000_155);
        let opcodes = replies
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect::<Vec<_>>();
        assert_eq!(
            opcodes,
            [0x05dc, 0x05e7, 0x05e8, 0x03f7, 0x03f8, 0x03fa, 0x05dd]
        );
        assert_eq!(
            &replies[1][4..],
            &[0, 0xa7, 0xd9, 0x5b, 0, 0, 0, 0],
            "0x05e7 acknowledges 0x05e6 and clears pending lock"
        );
        assert_eq!(&replies[2][4..], &[0, 0xa7, 0xd9, 0x5b, 0, 0, 0, 0]);
        assert!(replies[3][4..].is_empty(), "0x03f7 resets message buffer");
        let message = &replies[4][4..];
        assert_eq!(&message[..6], &[0, 0xa7, 0xd9, 0x5b, 0, 1]);
        let text = "This isn't available offline yet.";
        assert_eq!(message[6] as usize, text.len() + 1);
        assert_eq!(&message[7..7 + text.len()], text.as_bytes());
        let tail = &message[7 + text.len()..];
        assert_eq!(tail, &[0, 0, 131, 1, 0, 0, 0, 0, 0]);
        assert!(replies[5][4..].is_empty(), "0x03fa flushes message buffer");
        assert!(replies[6][4..].is_empty(), "0x05dd ends event");
    }

    #[test]
    fn npc_dialogue_encodes_title_lines_and_motion() {
        let replies = npc_dialogue(11_001_738, "Rebirth Test", &["Line one.", "Line two."], 131)
            .unwrap();
        let opcodes = replies
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect::<Vec<_>>();
        assert_eq!(
            opcodes,
            [0x05dc, 0x05e7, 0x05e8, 0x03f7, 0x03f8, 0x03f8, 0x03fa, 0x05dd]
        );
        assert_eq!(
            &replies[1][4..],
            &[11_001_738u32.to_be_bytes(), 0u32.to_be_bytes()].concat()
        );
        let first = &replies[4][4..];
        assert_eq!(&first[..4], &11_001_738u32.to_be_bytes());
        assert_eq!(&first[4..6], &1u16.to_be_bytes());
        assert_eq!(first[6] as usize, "Line one.".len() + 1);
        assert_eq!(&first[7..7 + "Line one.".len()], b"Line one.");
        let tail = &first[7 + "Line one.".len()..];
        assert_eq!(&tail[..3], &[0, 0, 131]);
        assert_eq!(tail[3] as usize, "Rebirth Test".len() + 1);
        assert_eq!(&tail[4..4 + "Rebirth Test".len() + 1], b"Rebirth Test\0");
        assert_eq!(&tail[4 + "Rebirth Test".len() + 1..], &[0, 0, 0, 0]);

        let second = &replies[5][4..];
        assert_eq!(&second[7..7 + "Line two.".len()], b"Line two.");
    }

    #[test]
    fn npc_dialogue_rejects_empty_lines_nul_and_oversized_text() {
        assert!(npc_dialogue(11_001_738, "NPC", &[], 131).is_err());
        assert!(npc_dialogue(11_001_738, "Bad\0Title", &["Hello"], 131).is_err());
        assert!(npc_dialogue(11_001_738, "NPC", &["Bad\0Line"], 131).is_err());
        let long_title = "a".repeat(48);
        let long_line = "a".repeat(252);
        assert!(npc_dialogue(11_001_738, &long_title, &["Hello"], 131).is_err());
        assert!(npc_dialogue(11_001_738, "NPC", &[&long_line], 131).is_err());
        let max_title = "a".repeat(47);
        let max_line = "a".repeat(251);
        assert!(npc_dialogue(11_001_738, &max_title, &[&max_line], 131).is_ok());
    }

    #[test]
    fn loaded_unlock_packet_matches_request_move_response() {
        assert_eq!(
            loaded(PLAYER_ACTOR_ID),
            vec![packet(0x1239, &[0, 0, 0, 16, 1, 164])]
        );
    }

    #[test]
    fn npc_dialogue_with_select_matches_2017_wire_layout_and_leaves_event_open() {
        let replies = npc_dialogue_with_select(
            11_000_153,
            "Masha",
            &["Accept?"],
            131,
            "Test Quest",
            &["Accept quest", "Not now"],
            true,
        )
        .unwrap();
        let opcodes = replies
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect::<Vec<_>>();
        assert_eq!(
            opcodes,
            [0x05dc, 0x05e7, 0x05e8, 0x03f7, 0x03f8, 0x03fa, 0x05f6],
            "must omit 0x05dd while awaiting client 0x05f7 choice"
        );
        let select = &replies[6][4..];
        let mut expected = Vec::new();
        expected.push(b"Test Quest".len() as u8 + 1);
        expected.extend_from_slice(b"Test Quest\0");
        expected.extend_from_slice(&[2, 0, 1]); // raw result_indices
        expected.push(2); // option count
        expected.push(b"Accept quest".len() as u8);
        expected.extend_from_slice(b"Accept quest");
        expected.push(b"Not now".len() as u8);
        expected.extend_from_slice(b"Not now");
        expected.extend_from_slice(&[1, 0]); // empty confirm tstr
        expected.push(1); // can_cancel
        expected.extend_from_slice(&0u32.to_be_bytes()); // timeout_secs
        assert_eq!(select, expected.as_slice());

        assert!(npc_dialogue_with_select(1, "M", &["Hi"], 131, "T", &[], true).is_err());
        assert!(npc_dialogue_with_select(1, "M", &["Hi"], 131, "T", &["bad\0opt"], true).is_err());
        let long_opt = "x".repeat(96);
        assert!(npc_dialogue_with_select(1, "M", &["Hi"], 131, "T", &[&long_opt], true).is_err());
        let too_many = vec!["a"; 65];
        assert!(npc_dialogue_with_select(1, "M", &["Hi"], 131, "T", &too_many, true).is_err());
    }

    #[test]
    fn quest_window_packets_match_2017_wire_layout() {
        let activate = quest_activate(
            10_000_001,
            [20_013_003, 0, 0],
            4,
            [11_001_738, 0, 0],
            [0, 0, 0],
            [1, 0, 0],
            0,
            0,
            0,
            80,
        );
        assert_eq!(u16::from_be_bytes([activate[2], activate[3]]), 0x1969);
        assert_eq!(activate.len() - 4, 81);
        assert_eq!(&activate[4..8], &10_000_001u32.to_be_bytes());
        assert_eq!(activate[8], 3);
        assert_eq!(&activate[9..13], &20_013_003u32.to_be_bytes());
        assert_eq!(activate[21], 4);
        assert_eq!(activate[22], 3);
        assert_eq!(&activate[23..27], &11_001_738u32.to_be_bytes());
        assert_eq!(activate[48], 3);
        assert_eq!(&activate[49..53], &1u32.to_be_bytes());
        assert_eq!(&activate[61..65], &0u32.to_be_bytes());
        assert_eq!(&activate[65..73], &0u64.to_be_bytes());
        assert_eq!(&activate[73..81], &0u64.to_be_bytes());
        assert_eq!(&activate[81..85], &80u32.to_be_bytes());

        assert_eq!(
            quest_count_update([1, 0, 0]),
            packet(0x1973, &[3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0])
        );
        assert_eq!(quest_status_update(2), packet(0x1987, &[2]));
        assert_eq!(quest_delete(), packet(0x198c, &[]));
    }

    #[test]
    fn player_gold_and_bootstrap_with_gold_encode_carried_gold() {
        assert_eq!(player_gold(80), packet(0x09ec, &80u64.to_be_bytes()));

        let ch = character(0);
        let packets = bootstrap_with_gold(&ch, 80).unwrap();
        let actor = packets
            .iter()
            .find(|p| u16::from_be_bytes([p[2], p[3]]) == 0x01ff)
            .unwrap();
        let mut cursor = PacketCursor {
            bytes: &actor[4..],
            offset: 0,
        };
        cursor.take(12); // ServerCharaID, CharaID, Unk1
        cursor.take(1); // Unk
        let name_len = cursor.u8() as usize;
        cursor.take(name_len);
        cursor.take(3 + 2 + 1 + 2 + 1 + 2 + 4 + 4 + 3 + 32 + 2);
        for _ in 0..3 {
            cursor.skip_u16_array();
        }
        cursor.skip_u8_array();
        cursor.take(4 + 1); // HyouiTarget, HyouiPart
        assert_eq!(cursor.take(8), &80u64.to_be_bytes());
    }

    #[test]
    fn mob_appear_delete_and_attack_result_match_2017_layouts() {
        let appear = mob_appear(17, 10_000_000, 63, 65, 300, 2, 30, 30);
        assert_eq!(u16::from_be_bytes([appear[2], appear[3]]), 0x1220);
        assert_eq!(appear.len() - 4, 29);
        assert_eq!(&appear[4..8], &17u32.to_be_bytes());
        assert_eq!(&appear[8..12], &10_000_000u32.to_be_bytes());
        assert_eq!(&appear[12..14], &[63, 65]);
        assert_eq!(&appear[14..16], &300u16.to_be_bytes());
        assert_eq!(appear[16], 2);
        assert_eq!(&appear[17..25], &30u64.to_be_bytes());
        assert_eq!(&appear[25..33], &30u64.to_be_bytes());

        assert_eq!(mob_delete(17), packet(0x1225, &17u32.to_be_bytes()));

        let hit = attack_result(16, 17, 0, 10, 0x0001, 800);
        assert_eq!(u16::from_be_bytes([hit[2], hit[3]]), 0x0fa1);
        assert_eq!(hit.len() - 4, 45);
        assert_eq!(&hit[4..8], &16u32.to_be_bytes());
        assert_eq!(&hit[8..12], &17u32.to_be_bytes());
        assert_eq!(hit[12], 0);
        assert_eq!(&hit[13..21], &10u64.to_be_bytes());
        assert_eq!(&hit[37..41], &0x0001u32.to_be_bytes());
        assert_eq!(&hit[41..45], &800u32.to_be_bytes());
        assert_eq!(&hit[45..49], &800u32.to_be_bytes());

        let vitals = player_vitals(16, 80, 40, 20, 30);
        assert_eq!(u16::from_be_bytes([vitals[2], vitals[3]]), 0x021c);
        assert_eq!(vitals.len() - 4, 33);
        assert_eq!(vitals[8], 3);
        assert_eq!(&vitals[9..17], &80u64.to_be_bytes());

        assert_eq!(tile_to_world(63, 65, 128, 128), (-50, -150));
        assert_eq!(
            actor_move(17, -50, -150, 90, 1),
            packet(0x11f9, &[0, 0, 0, 17, 0xff, 0xce, 0xff, 0x6a, 0, 90, 0, 1])
        );
    }

    #[test]
    fn item_drop_appear_and_disappear_match_2017_layouts() {
        let drop = item_drop_appear(0x4000_0000, 10_002_800, 63, 65, 1);
        assert_eq!(u16::from_be_bytes([drop[2], drop[3]]), 0x07d5);
        assert_eq!(drop.len() - 4, 28);
        assert_eq!(&drop[4..8], &0x4000_0000u32.to_be_bytes());
        assert_eq!(&drop[8..12], &10_002_800u32.to_be_bytes());
        assert_eq!(&drop[12..14], &[63, 65]);
        assert_eq!(&drop[14..16], &1u16.to_be_bytes());
        assert_eq!(drop[24], 1); // identified
        assert_eq!(&drop[25..27], &[1, 0]); // empty comment tstr
        assert_eq!(
            item_drop_disappear(0x4000_0000, 1, 16),
            packet(0x07df, &[0x40, 0, 0, 0, 1, 0, 0, 0, 16])
        );
    }

    #[test]
    fn item_data_packets_match_2017_lengths_and_bootstrap_order() {
        let info = item_info(100, 10_002_800, 2, 1);
        assert_eq!(u16::from_be_bytes([info[2], info[3]]), 0x0203);
        assert_eq!(info.len() - 4, 213);
        assert_eq!(&info[4..6], &[0x00, 211]);
        assert_eq!(&info[6..10], &100u32.to_be_bytes());
        assert_eq!(&info[10..14], &10_002_800u32.to_be_bytes());
        assert_eq!(info[18], 2);
        assert_eq!(&info[19..23], &0u32.to_be_bytes());
        assert_eq!(&info[23..27], &1u32.to_be_bytes());
        assert_eq!(&info[76..78], &1u16.to_be_bytes());

        let added = item_add(100, 10_002_800, 2, 1);
        assert_eq!(u16::from_be_bytes([added[2], added[3]]), 0x09d4);
        assert_eq!(added.len() - 4, 212);
        assert_eq!(added[4], 211);
        assert_eq!(&added[5..9], &100u32.to_be_bytes());
        assert_eq!(&added[9..13], &10_002_800u32.to_be_bytes());

        assert_eq!(
            item_count_update(100, 3),
            packet(0x09cf, &[0, 0, 0, 100, 0, 3])
        );

        let item = crate::store::PersistedItem {
            instance_slot: 100,
            container: 2,
            item_id: 10_002_800,
            count: 1,
            durability: 0,
            identified: true,
        };
        let packets = bootstrap_with_state(&character(0), 0, &[item]).unwrap();
        let opcodes = packets
            .iter()
            .map(|p| u16::from_be_bytes([p[2], p[3]]))
            .collect::<Vec<_>>();
        assert_eq!(&opcodes[4..7], &[0x1a5f, 0x0203, 0x0203]);
        assert_eq!(&packets[5][4..6], &[0x00, 211]);
        assert_eq!(&packets[6][4..], &[0x02, 0x00]);
    }
}
