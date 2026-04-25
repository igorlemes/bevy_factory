use bevy::prelude::*;

use crate::ids::ItemId;

/// Moves items from a source entity to a target entity.
#[derive(Component, Debug, Clone, Reflect)]
#[reflect(Component)]
pub struct Inserter {
    pub source: Entity,
    pub target: Entity,
    pub held_item: Option<ItemId>,
    pub transfer_rate_ticks: u32,
    pub current_cooldown: u32,
}
