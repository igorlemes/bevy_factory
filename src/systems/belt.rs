use bevy::prelude::*;

use crate::components::belt::{BeltSegment, FIXED_ONE};
use crate::events::{BeltOverflow, ItemTransferred};

pub fn process_belts(
    mut belts: Query<(Entity, &mut BeltSegment)>,
    mut transferred: MessageWriter<ItemTransferred>,
    _overflow: MessageWriter<BeltOverflow>,
) {
    // Phase 1 — advance item progress on every belt.
    let mut candidates: Vec<(Entity, Entity, u32)> = Vec::new();

    for (entity, mut belt) in &mut belts {
        let speed = belt.speed;
        for (_, progress) in belt.buffer.iter_mut() {
            *progress = progress.saturating_add(speed);
        }
        // If front item reached the end, record a transfer candidate.
        if let Some(next) = belt.next_belt {
            if let Some(&(item_id, progress)) = belt.buffer.front() {
                if progress >= FIXED_ONE {
                    candidates.push((entity, next, item_id.0));
                }
            }
        }
    }

    // Phase 2 — validate target capacity and apply transfers.
    // We process sequentially; for linear chains this is sufficient.
    for (from, to, item_id_raw) in candidates {
        let item_id = crate::ids::ItemId(item_id_raw);

        let can_enter = if let Ok((_, target_belt)) = belts.get(to) {
            target_belt.can_accept()
        } else {
            false
        };

        if !can_enter {
            // Belt is jammed — optionally emit overflow event once per tick.
            // For now we skip to avoid spam; could track a "jammed" flag.
            continue;
        }

        // Remove from source
        if let Ok((_, mut from_belt)) = belts.get_mut(from) {
            if from_belt.buffer.front().map_or(false, |&(id, _)| id.0 == item_id_raw) {
                from_belt.buffer.pop_front();
            } else {
                continue;
            }
        }

        // Push to target
        if let Ok((_, mut to_belt)) = belts.get_mut(to) {
            to_belt.buffer.push_back((item_id, 0));
            transferred.write(ItemTransferred {
                from,
                to,
                item_id,
            });
        }
    }
}
