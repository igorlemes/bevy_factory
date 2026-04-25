use bevy::prelude::*;
use std::collections::VecDeque;

use crate::ids::ItemId;

/// Fixed-point unit where `FIXED_ONE = 1.0` tile of progress.
pub type FixedProgress = u32;
pub const FIXED_ONE: FixedProgress = 1 << 16; // 65536 = 1.0 tile

/// Default belt speed: ~0.05 tiles/tick.
pub const DEFAULT_BELT_SPEED: FixedProgress = FIXED_ONE / 20;

/// Minimum spacing between items on a belt (~0.1 tiles).
pub const MIN_ITEM_SPACING: FixedProgress = FIXED_ONE / 10;

/// A contiguous belt segment backed by a `VecDeque` of item slots.
/// Items are **not** individual `Entity` values — they are raw `(ItemId, progress)` tuples.
#[derive(Component, Debug, Clone, Reflect)]
#[reflect(Component)]
pub struct BeltSegment {
    pub buffer: VecDeque<(ItemId, FixedProgress)>,
    pub length: f32,
    pub speed: FixedProgress,
    pub next_belt: Option<Entity>,
}

impl BeltSegment {
    pub fn new(length: f32) -> Self {
        Self {
            buffer: VecDeque::new(),
            length,
            speed: DEFAULT_BELT_SPEED,
            next_belt: None,
        }
    }

    /// Maximum number of items that can fit on this belt based on physical length.
    pub fn max_items(&self) -> usize {
        let length_fixed = (self.length * FIXED_ONE as f32) as FixedProgress;
        (length_fixed / MIN_ITEM_SPACING.max(1)) as usize
    }

    /// Whether there is enough space at the back for a new item to enter.
    pub fn can_accept(&self) -> bool {
        if self.buffer.len() >= self.max_items() {
            return false;
        }
        self.buffer.is_empty()
            || self.buffer.back().map_or(true, |(_, p)| *p > MIN_ITEM_SPACING)
    }
}
