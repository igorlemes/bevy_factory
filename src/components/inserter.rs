use bevy::prelude::*;

/// Moves items from a source entity to a target entity.
#[derive(Component, Debug, Clone)]
pub struct Inserter {
    pub source: Entity,
    pub target: Entity,
    pub held_item: Option<u32>,
    pub transfer_rate_ticks: u32,
    pub current_cooldown: u32,
}
