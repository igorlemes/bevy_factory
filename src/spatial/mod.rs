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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let pos = GridPosition::new(5, 3);

        index.insert(entity, pos, &Footprint::SINGLE);

        assert_eq!(index.get(pos), Some(entity));
        assert_eq!(index.get(GridPosition::new(0, 0)), None);
        assert_eq!(index.entity_count(), 1);
        assert_eq!(index.cell_count(), 1);
    }

    #[test]
    fn test_remove() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let pos = GridPosition::new(5, 3);

        index.insert(entity, pos, &Footprint::SINGLE);
        index.remove(entity);

        assert_eq!(index.get(pos), None);
        assert_eq!(index.entity_count(), 0);
        assert_eq!(index.cell_count(), 0);
    }

    #[test]
    fn test_overwrite_position() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let old_pos = GridPosition::new(5, 3);
        let new_pos = GridPosition::new(10, 7);

        index.insert(entity, old_pos, &Footprint::SINGLE);
        index.insert(entity, new_pos, &Footprint::SINGLE);

        assert_eq!(index.get(old_pos), None);
        assert_eq!(index.get(new_pos), Some(entity));
        assert_eq!(index.entity_count(), 1);
        assert_eq!(index.cell_count(), 1);
    }

    #[test]
    fn test_neighbor_lookup() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let pos = GridPosition::new(5, 3);

        index.insert(entity, pos, &Footprint::SINGLE);

        assert_eq!(index.get_neighbor(pos, Direction::North), None);
        assert_eq!(index.get_neighbor(pos, Direction::South), None);
        assert_eq!(index.get_neighbor(pos, Direction::East), None);
        assert_eq!(index.get_neighbor(pos, Direction::West), None);

        let north_entity = Entity::from(2);
        index.insert(north_entity, pos.offset(0, 1), &Footprint::SINGLE);
        assert_eq!(index.get_neighbor(pos, Direction::North), Some(north_entity));
    }

    #[test]
    fn test_is_occupied() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let pos = GridPosition::new(5, 3);

        index.insert(entity, pos, &Footprint::SINGLE);

        assert!(index.is_occupied(pos, &Footprint::SINGLE));
        assert!(!index.is_occupied(GridPosition::new(0, 0), &Footprint::SINGLE));
    }

    #[test]
    fn test_entities_in_area() {
        let mut index = SpatialIndex::default();
        let e1 = Entity::from(1);
        let e2 = Entity::from(2);

        index.insert(e1, GridPosition::new(0, 0), &Footprint::SINGLE);
        index.insert(e2, GridPosition::new(1, 1), &Footprint::SINGLE);

        let area = Footprint { width: 2, height: 2 };
        let entities = index.entities_in_area(GridPosition::new(0, 0), &area);

        assert_eq!(entities.len(), 2);
        assert!(entities.contains(&e1));
        assert!(entities.contains(&e2));
    }

    #[test]
    fn test_large_footprint() {
        let mut index = SpatialIndex::default();
        let entity = Entity::from(1);
        let pos = GridPosition::new(0, 0);
        let footprint = Footprint { width: 3, height: 2 };

        index.insert(entity, pos, &footprint);

        assert_eq!(index.cell_count(), 6);
        assert_eq!(index.entity_count(), 1);

        // All cells in the footprint should map to the same entity
        for x in 0..3 {
            for y in 0..2 {
                assert_eq!(index.get(GridPosition::new(x, y)), Some(entity));
            }
        }

        // Outside cells should be empty
        assert_eq!(index.get(GridPosition::new(3, 0)), None);
    }

    #[test]
    fn test_footprint_overlap_prevention() {
        let mut index = SpatialIndex::default();
        let e1 = Entity::from(1);

        index.insert(e1, GridPosition::new(0, 0), &Footprint { width: 2, height: 2 });

        // Overlapping footprint should detect the occupied cell
        assert!(index.is_occupied(GridPosition::new(1, 1), &Footprint::SINGLE));

        // Non-overlapping footprint should be free
        assert!(!index.is_occupied(GridPosition::new(2, 2), &Footprint::SINGLE));
    }

    #[test]
    fn test_grid_position_neighbors() {
        let pos = GridPosition::new(5, 5);
        let neighbors = pos.neighbors_4();

        assert!(neighbors.contains(&GridPosition::new(5, 6))); // North
        assert!(neighbors.contains(&GridPosition::new(6, 5))); // East
        assert!(neighbors.contains(&GridPosition::new(5, 4))); // South
        assert!(neighbors.contains(&GridPosition::new(4, 5))); // West
    }

    #[test]
    fn test_direction_offset() {
        assert_eq!(Direction::North.offset(), (0, 1));
        assert_eq!(Direction::South.offset(), (0, -1));
        assert_eq!(Direction::East.offset(), (1, 0));
        assert_eq!(Direction::West.offset(), (-1, 0));
    }

    #[test]
    fn test_direction_rotations() {
        assert_eq!(Direction::North.rotate_cw(), Direction::East);
        assert_eq!(Direction::East.rotate_cw(), Direction::South);
        assert_eq!(Direction::South.rotate_cw(), Direction::West);
        assert_eq!(Direction::West.rotate_cw(), Direction::North);

        assert_eq!(Direction::North.rotate_ccw(), Direction::West);
        assert_eq!(Direction::West.rotate_ccw(), Direction::South);
        assert_eq!(Direction::South.rotate_ccw(), Direction::East);
        assert_eq!(Direction::East.rotate_ccw(), Direction::North);
    }

    #[test]
    fn test_footprint_iter_offsets() {
        let fp = Footprint { width: 2, height: 3 };
        let offsets: Vec<(i32, i32)> = fp.iter_offsets().collect();
        assert_eq!(offsets.len(), 6);
        assert!(offsets.contains(&(0, 0)));
        assert!(offsets.contains(&(1, 0)));
        assert!(offsets.contains(&(0, 1)));
        assert!(offsets.contains(&(1, 1)));
        assert!(offsets.contains(&(0, 2)));
        assert!(offsets.contains(&(1, 2)));
    }

    #[test]
    fn test_grid_position_with_layer() {
        let pos = GridPosition::with_layer(1, 2, 3);
        assert_eq!(pos.x, 1);
        assert_eq!(pos.y, 2);
        assert_eq!(pos.layer, 3);
    }

    #[test]
    fn test_direction_opposite() {
        assert_eq!(Direction::North.opposite(), Direction::South);
        assert_eq!(Direction::South.opposite(), Direction::North);
        assert_eq!(Direction::East.opposite(), Direction::West);
        assert_eq!(Direction::West.opposite(), Direction::East);
    }

    #[test]
    fn test_direction_all() {
        assert_eq!(Direction::ALL.len(), 4);
        assert!(Direction::ALL.contains(&Direction::North));
        assert!(Direction::ALL.contains(&Direction::East));
        assert!(Direction::ALL.contains(&Direction::South));
        assert!(Direction::ALL.contains(&Direction::West));
    }
}
