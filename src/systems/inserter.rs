use bevy::prelude::*;
use crate::components::inserter::Inserter;
use crate::components::inventory::Inventory;
use crate::components::belt::BeltSegment;

pub fn process_inserters(
    mut inserters: Query<&mut Inserter>,
    mut inventories: Query<&mut Inventory>,
    mut belts: Query<&mut BeltSegment>,
) {
    for mut inserter in &mut inserters {
        if inserter.current_cooldown > 0 {
            inserter.current_cooldown -= 1;
            continue;
        }

        if let Some(item) = inserter.held_item {
            // Try to push held item into target
            let target = inserter.target;
            let pushed = if let Ok(mut inv) = inventories.get_mut(target) {
                if inv.can_add(item, 1) {
                    inv.add(item, 1);
                    true
                } else {
                    false
                }
            } else if let Ok(mut belt) = belts.get_mut(target) {
                let can_enter = belt.buffer.is_empty()
                    || belt.buffer.back().map_or(true, |(_, p)| *p > 0.1);
                if can_enter {
                    belt.buffer.push_back((item, 0.0));
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if pushed {
                inserter.held_item = None;
                inserter.current_cooldown = inserter.transfer_rate_ticks;
            }
        } else {
            // Try to pull item from source
            let source = inserter.source;
            let item = if let Ok(mut inv) = inventories.get_mut(source) {
                inv.pop_any()
            } else if let Ok(mut belt) = belts.get_mut(source) {
                belt.buffer.pop_back().map(|(item, _)| item)
            } else {
                None
            };

            if item.is_some() {
                inserter.held_item = item;
                inserter.current_cooldown = inserter.transfer_rate_ticks;
            }
        }
    }
}
