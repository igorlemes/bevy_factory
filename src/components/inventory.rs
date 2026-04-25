use bevy::prelude::*;
use std::collections::HashMap;

/// Simple inventory backed by a `HashMap`.
#[derive(Component, Debug, Clone)]
pub struct Inventory {
    pub slots: HashMap<u32, u16>,
    pub max_capacity: u16,
}

impl Inventory {
    pub fn new(max_capacity: u16) -> Self {
        Self {
            slots: HashMap::new(),
            max_capacity,
        }
    }

    pub fn total_count(&self) -> u16 {
        self.slots.values().sum()
    }

    pub fn can_add(&self, item_id: u32, count: u16) -> bool {
        let current = self.slots.get(&item_id).copied().unwrap_or(0);
        self.total_count().saturating_add(count) <= self.max_capacity
            && current.saturating_add(count) <= u16::MAX
    }

    pub fn add(&mut self, item_id: u32, count: u16) {
        *self.slots.entry(item_id).or_insert(0) += count;
    }

    pub fn remove(&mut self, item_id: u32, count: u16) -> bool {
        if let Some(entry) = self.slots.get_mut(&item_id) {
            if *entry >= count {
                *entry -= count;
                if *entry == 0 {
                    self.slots.remove(&item_id);
                }
                return true;
            }
        }
        false
    }

    /// Remove and return any single item ID.
    pub fn pop_any(&mut self) -> Option<u32> {
        let item_id = *self.slots.keys().next()?;
        if self.remove(item_id, 1) {
            Some(item_id)
        } else {
            None
        }
    }
}
