use bevy::prelude::*;
use std::collections::VecDeque;

/// A contiguous belt segment backed by a `VecDeque` of item slots.
/// Items are **not** individual `Entity` values — they are raw `(item_id, progress)` tuples.
#[derive(Component, Debug, Clone)]
pub struct BeltSegment {
    pub buffer: VecDeque<(u32, f32)>,
    pub length: f32,
    pub next_belt: Option<Entity>,
}

impl BeltSegment {
    pub fn new(length: f32) -> Self {
        Self {
            buffer: VecDeque::new(),
            length,
            next_belt: None,
        }
    }
}
