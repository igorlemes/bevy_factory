use bevy::prelude::*;

use crate::components::belt::BeltSegment;
use crate::components::inserter::Inserter;
use crate::components::inventory::Inventory;
use crate::events::ItemTransferred;

pub fn process_inserters(
    mut inserters: Query<&mut Inserter>,
    mut inventories: Query<&mut Inventory>,
    mut belts: Query<&mut BeltSegment>,
    mut transferred: MessageWriter<ItemTransferred>,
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
                if belt.can_accept() {
                    belt.buffer.push_back((item, 0));
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if pushed {
                transferred.write(ItemTransferred {
                    from: inserter.source,
                    to: target,
                    item_id: item,
                });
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
