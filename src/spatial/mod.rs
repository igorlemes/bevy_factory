use bevy::prelude::*;
use std::collections::HashMap;

use crate::components::direction::Direction;

/// Logical factory-grid coordinate.
///
/// - `x` → right
/// - `y` → up (logical; adapters may flip for screen-space)
/// - `layer` → map page / elevation. 0 = ground.
#[derive(Component, Reflect, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[reflect(Component)]
pub struct GridPosition {
    pub x: i32,
    pub y: i32,
    pub layer: i32,
}

impl GridPosition {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y, layer: 0 }
    }

    pub const fn with_layer(x: i32, y: i32, layer: i32) -> Self {
        Self { x, y, layer }
    }

    pub fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }

    /// The four orthogonal neighbors.
    pub fn neighbors_4(self) -> [Self; 4] {
        [
            self.offset(0, 1),
            self.offset(1, 0),
            self.offset(0, -1),
            self.offset(-1, 0),
        ]
    }

    /// Neighbor in a specific cardinal direction.
    pub fn neighbor(self, dir: Direction) -> Self {
        let (dx, dy) = dir.offset();
        self.offset(dx, dy)
    }
}

/// How many cells a building occupies. Anchor is bottom-left relative to `GridPosition`.
#[derive(Component, Reflect, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[reflect(Component)]
pub struct Footprint {
    pub width: u32,
    pub height: u32,
}

impl Footprint {
    pub const SINGLE: Self = Self { width: 1, height: 1 };

    pub fn iter_offsets(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.width).flat_map(move |dx| (0..self.height).map(move |dy| (dx as i32, dy as i32)))
    }
}

/// Gameplay spatial index. **Never** queries tilemap entities directly.
///
/// Maps `GridPosition` → `Entity` for fast spatial lookups.
/// Also tracks which cells each entity occupies for efficient removal.
#[derive(Resource, Default, Debug)]
pub struct SpatialIndex {
    cells: HashMap<GridPosition, Entity>,
    entity_cells: HashMap<Entity, Vec<GridPosition>>,
}

impl SpatialIndex {
    /// Insert or update an entity's footprint in the index.
    /// Any previous footprint for this entity is removed first.
    pub fn insert(&mut self, entity: Entity, anchor: GridPosition, footprint: &Footprint) {
        self.remove(entity);
        let mut positions = Vec::with_capacity((footprint.width * footprint.height) as usize);
        for (dx, dy) in footprint.iter_offsets() {
            let pos = GridPosition::new(anchor.x + dx, anchor.y + dy);
            self.cells.insert(pos, entity);
            positions.push(pos);
        }
        self.entity_cells.insert(entity, positions);
    }

    /// Remove an entity and all its occupied cells from the index.
    pub fn remove(&mut self, entity: Entity) {
        if let Some(positions) = self.entity_cells.remove(&entity) {
            for pos in positions {
                self.cells.remove(&pos);
            }
        }
    }

    /// Get the entity at a specific grid position, if any.
    pub fn get(&self, pos: GridPosition) -> Option<Entity> {
        self.cells.get(&pos).copied()
    }

    /// Get the entity in a specific direction from a position.
    pub fn get_neighbor(&self, pos: GridPosition, dir: Direction) -> Option<Entity> {
        self.get(pos.neighbor(dir))
    }

    /// Check if any cell in the given footprint is already occupied.
    pub fn is_occupied(&self, anchor: GridPosition, footprint: &Footprint) -> bool {
        for (dx, dy) in footprint.iter_offsets() {
            let pos = GridPosition::new(anchor.x + dx, anchor.y + dy);
            if self.cells.contains_key(&pos) {
                return true;
            }
        }
        false
    }

    /// Returns all entities occupying cells in the given footprint.
    pub fn entities_in_area(&self, anchor: GridPosition, footprint: &Footprint) -> Vec<Entity> {
        let mut result = Vec::new();
        for (dx, dy) in footprint.iter_offsets() {
            let pos = GridPosition::new(anchor.x + dx, anchor.y + dy);
            if let Some(entity) = self.cells.get(&pos) {
                if !result.contains(entity) {
                    result.push(*entity);
                }
            }
        }
        result
    }

    /// Returns the number of entities currently tracked.
    pub fn entity_count(&self) -> usize {
        self.entity_cells.len()
    }

    /// Returns the total number of occupied cells.
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }
}

/// Keep the spatial index in sync with added/changed/removed `GridPosition` components.
pub fn update_spatial_index(
    mut index: ResMut<SpatialIndex>,
    added: Query<(Entity, &GridPosition, Option<&Footprint>), Added<GridPosition>>,
    changed: Query<(Entity, &GridPosition, Option<&Footprint>), Changed<GridPosition>>,
    mut removed: RemovedComponents<GridPosition>,
) {
    // Process removals first so re-spawning at the same position works correctly.
    for e in removed.read() {
        index.remove(e);
    }

    // Changed includes added, but we handle them separately to avoid double-processing.
    // Only process changed entries that were NOT added this frame.
    for (e, pos, fp) in changed.iter() {
        if added.get(e).is_ok() {
            continue;
        }
        index.remove(e);
        index.insert(e, *pos, fp.unwrap_or(&Footprint::SINGLE));
    }

    for (e, pos, fp) in added.iter() {
        index.insert(e, *pos, fp.unwrap_or(&Footprint::SINGLE));
    }
}
