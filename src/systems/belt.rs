use bevy::prelude::*;
use crate::components::belt::BeltSegment;

pub fn process_belts(mut belts: Query<(Entity, &mut BeltSegment)>) {
    const BELT_SPEED_DELTA: f32 = 0.05;
    const MIN_ITEM_SPACING: f32 = 0.1;

    // Phase 1 — advance item progress on every belt.
    let mut candidates: Vec<(Entity, Entity, u32)> = Vec::new();

    for (entity, mut belt) in &mut belts {
        for (_, progress) in belt.buffer.iter_mut() {
            *progress += BELT_SPEED_DELTA;
        }

        // If front item reached the end, record a transfer candidate.
        if let Some(next) = belt.next_belt {
            if let Some(&(item_id, progress)) = belt.buffer.front() {
                if progress >= 1.0 {
                    candidates.push((entity, next, item_id));
                }
            }
        }
    }

    // Phase 2 — validate target capacity and apply transfers.
    // We process sequentially; for linear chains this is sufficient.
    for (from, to, item_id) in candidates {
        let can_enter = if let Ok((_, target_belt)) = belts.get(to) {
            target_belt.buffer.is_empty()
                || target_belt.buffer.back().map_or(true, |(_, p)| *p > MIN_ITEM_SPACING)
        } else {
            false
        };

        if !can_enter {
            continue;
        }

        // Remove from source
        if let Ok((_, mut from_belt)) = belts.get_mut(from) {
            if from_belt.buffer.front().map_or(false, |&(id, _)| id == item_id) {
                from_belt.buffer.pop_front();
            } else {
                continue;
            }
        }

        // Push to target
        if let Ok((_, mut to_belt)) = belts.get_mut(to) {
            to_belt.buffer.push_back((item_id, 0.0));
        }
    }
}
