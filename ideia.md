Here is a structured technical specification designed to be fed directly to a coding agent. It defines the exact architecture for a `FactoryPlugin` in Bevy 0.18, focusing purely on deterministic logic and execution, completely decoupled from rendering.

***

### Prompt for Agent: Bevy 0.18 Factory Logic Plugin Specification

**Role:** You are an expert Rust and Bevy 0.18 developer. 
**Task:** Implement the `FactoryPlugin` crate. This plugin handles the headless, deterministic simulation of a factory game (similar to Factorio/Dyson Sphere Program). It must strictly separate logic from rendering.



#### 1. Architecture Guidelines
* **Target:** Bevy 0.18.
* **Performance:** Use segmented buffers for belts. Items on belts must NOT be individual Bevy `Entity` instances. They must be raw data (e.g., `u32` Item IDs) inside a `VecDeque` or similar buffer to ensure high performance.
* **Determinism:** The simulation must be driven by a fixed `SimulationTick` resource, not wall-clock `Time<Real>`, to support future time-travel and rollback mechanics.
* **Modularity:** Expose a `FactoryPlugin` that registers all components, resources, and ordered systems.

#### 2. Core Data Structures (Resources & Types)
Implement the following global resources to define the game's static data:

* **`ItemRegistry`**: Maps a `u32` (Item ID) to metadata (name, stack size).
* **`RecipeRegistry`**: Maps a `u32` (Recipe ID) to a `Recipe` struct.
    * `Recipe` needs: `inputs: Vec<(u32, u16)>` (Item ID, Count), `outputs: Vec<(u32, u16)>`, and `processing_ticks: u32`.
* **`SimulationTick`**: A `Resource` containing `pub current_tick: u64`.

#### 3. ECS Components
Implement the following components with `#[derive(Component, Debug, Clone)]`:

* **`BeltSegment`**: 
    * `buffer: VecDeque<(u32, f32)>` (Item ID, positional progress 0.0 to 1.0).
    * `length: f32` (Physical length of the belt to calculate speed).
    * `next_belt: Option<Entity>` (The entity ID of the connected forward belt).
* **`Inventory`**:
    * `slots: HashMap<u32, u16>` (Item ID to Count).
    * `max_capacity: u16`.
* **`Assembler`**:
    * `current_recipe: Option<u32>`.
    * `progress_ticks: u32`.
    * `state: AssemblerState` (Enum: Idle, Working, OutputFull, MissingInput).
* **`Inserter`** (or Sorter):
    * `source: Entity` (Belt or Assembler).
    * `target: Entity` (Belt or Assembler).
    * `held_item: Option<u32>`.
    * `transfer_rate_ticks: u32`.
    * `current_cooldown: u32`.

#### 4. System Sets & Scheduling
Define a custom schedule or leverage Bevy's `FixedUpdate`. Create a `SystemSet` hierarchy to prevent race conditions:

```rust
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactorySet {
    TickAdvance,
    InserterLogic,
    ProductionLogic,
    BeltLogistics,
}
```
Configure the sets: `TickAdvance` -> `InserterLogic` -> `ProductionLogic` -> `BeltLogistics`.

#### 5. Core Systems to Implement
Write the following systems and ensure they operate lockstep with `SimulationTick`:

1.  **`advance_tick`**: Increments the `SimulationTick` resource.
2.  **`process_inserters`**: 
    * Decrements cooldowns. 
    * If cooldown is 0, attempt to pop an item from the `source` entity's `Inventory` or `BeltSegment` (end of buffer) and push to the `target` entity. Reset cooldown if successful.
3.  **`process_assemblers`**: 
    * Iterate over `Assembler` + `mut Inventory`.
    * If `state == Working`, increment progress. If `progress >= recipe.processing_ticks`, consume input counts, add output counts to inventory, and reset progress.
    * Update `state` based on inventory checks (e.g., stop if output is full).
4.  **`process_belts`**:
    * Iterate over `BeltSegment` components.
    * Advance the `f32` progress of all items in the `VecDeque` by a fixed belt speed delta.
    * If the front item reaches `1.0` progress, check the `next_belt` entity. If the target belt has capacity (distance between its last item and start is sufficient), `pop_front` the item and `push_back` to the next belt at `0.0` progress.

#### 6. Output Requirements
* Provide the full, compilable Rust code for the `factory_core.rs` module.
* Use Bevy 0.18 syntax for queries (`Query<(Entity, &mut BeltSegment)>`), commands, and app builder (`app.add_systems(...)`).
* Include a basic unit test module (`#[cfg(test)]`) using `App::new()` to verify that an item transfers correctly from an Assembler -> Inserter -> Belt.

Yes. The trick is to **own the logical coordinate space** inside your plugin and treat every tilemap crate as a *visual backend* that you translate into, never depend on.

Here is the architecture.

### 1. Core module — zero tilemap dependencies

Define `GridPosition`, `Footprint`, and a `SpatialIndex` that all your factory systems (belts, inserters, power) query directly.

````rust
use bevy::prelude::*;
use std::collections::HashMap;

/// Logical factory-grid coordinate.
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
    pub fn neighbors_4(self) -> [Self; 4] {
        [
            self.offset(0, 1),
            self.offset(1, 0),
            self.offset(0, -1),
            self.offset(-1, 0),
        ]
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
#[derive(Resource, Default, Debug)]
pub struct SpatialIndex {
    cells: HashMap<GridPosition, Entity>,
    entity_cells: HashMap<Entity, Vec<GridPosition>>,
}

impl SpatialIndex {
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

    pub fn remove(&mut self, entity: Entity) {
        if let Some(positions) = self.entity_cells.remove(&entity) {
            for pos in positions {
                self.cells.remove(&pos);
            }
        }
    }

    pub fn get(&self, pos: GridPosition) -> Option<Entity> {
        self.cells.get(&pos).copied()
    }

    pub fn get_neighbor(&self, pos: GridPosition, dir: crate::direction::Direction) -> Option<Entity> {
        let next = match dir {
            // assuming Direction is N/S/E/W with integer offsets
            crate::direction::Direction::North => pos.offset(0, 1),
            crate::direction::Direction::South => pos.offset(0, -1),
            crate::direction::Direction::East  => pos.offset(1, 0),
            crate::direction::Direction::West  => pos.offset(-1, 0),
        };
        self.get(next)
    }
}

/// Keep the index in sync.
pub fn update_spatial_index(
    mut index: ResMut<SpatialIndex>,
    added: Query<(Entity, &GridPosition, Option<&Footprint>), Added<GridPosition>>,
    changed: Query<(Entity, &GridPosition, Option<&Footprint>), Changed<GridPosition>>,
    mut removed: RemovedComponents<GridPosition>,
) {
    for e in removed.read() {
        index.remove(e);
    }
    for (e, pos, fp) in changed.iter() {
        index.remove(e);
        index.insert(e, *pos, fp.unwrap_or(&Footprint::SINGLE));
    }
    for (e, pos, fp) in added.iter() {
        index.insert(e, *pos, fp.unwrap_or(&Footprint::SINGLE));
    }
}
````

### 2. Cargo features for each backend

Add optional dependencies in Cargo.toml and gate every adapter module.

````toml
[features]
default = []
bevy_ecs_tilemap   = ["dep:bevy_ecs_tilemap"]
bevy_simple_tilemap = ["dep:bevy_simple_tilemap"]
bevy_voxel_world   = ["dep:bevy_voxel_world"]

[dependencies]
bevy = "0.15"
hashbrown = "0.15"

bevy_ecs_tilemap    = { version = "0.15", optional = true }
bevy_simple_tilemap = { version = "0.15", optional = true }
bevy_voxel_world    = { version = "0.8", optional = true }
````

### 3. Thin translation adapters

Each adapter lives in its own `#[cfg(feature = "...")]` module and only does **coordinate conversion** (and optionally a visual sync system). Your factory logic never calls these.

#### bevy_ecs_tilemap
This crate uses `TilePos { x: u32, y: u32 }` relative to a map entity and usually renders Y-down.

````rust
use bevy::prelude::*;
use bevy_ecs_tilemap::tiles::TilePos;
use crate::spatial::GridPosition;

/// Per-layer mapping config.
#[derive(Resource, Clone, Debug)]
pub struct EcsTilemapMapping {
    pub tilemap_entity: Entity,
    /// Logical (0,0) maps to this TilePos offset.
    pub origin: IVec2,
    pub map_size: UVec2,
    /// If true, logical +y maps to decreasing `TilePos.y` (screen-space).
    pub flip_y: bool,
}

pub fn to_tile_pos(map: &EcsTilemapMapping, pos: GridPosition) -> Option<TilePos> {
    let local = IVec2::new(pos.x, pos.y) - map.origin;
    if local.x < 0 || local.y < 0 {
        return None;
    }
    let mut tx = local.x as u32;
    let mut ty = local.y as u32;
    if map.flip_y {
        ty = map.map_size.y.saturating_sub(1).saturating_sub(ty);
    }
    if tx >= map.map_size.x || ty >= map.map_size.y {
        return None;
    }
    Some(TilePos { x: tx, y: ty })
}

pub fn from_tile_pos(map: &EcsTilemapMapping, pos: TilePos) -> GridPosition {
    let y = if map.flip_y {
        map.map_size.y as i32 - 1 - pos.y as i32
    } else {
        pos.y as i32
    };
    GridPosition::with_layer(
        pos.x as i32 + map.origin.x,
        y + map.origin.y,
        0, // layer inferred from which Mapping resource you read
    )
}
````

#### bevy_simple_tilemap
Usually accepts `IVec2` directly, so the adapter is trivial.

````rust
use bevy::prelude::*;
use crate::spatial::GridPosition;

pub fn to_tile_pos(pos: GridPosition) -> IVec2 {
    IVec2::new(pos.x, pos.y)
}

pub fn from_tile_pos(pos: IVec2, layer: i32) -> GridPosition {
    GridPosition::with_layer(pos.x, pos.y, layer)
}
````

#### bevy_voxel_world
Voxel worlds treat **Y as up**, whereas your factory floor is likely X=right, Y=forward, layer=up. Swap axes at the boundary.

````rust
use bevy::prelude::*;
use crate::spatial::GridPosition;

/// Maps factory XZ floor plane to voxel XZ, and factory `layer` to voxel Y (up).
pub fn to_voxel(pos: GridPosition) -> IVec3 {
    IVec3::new(pos.x, pos.layer, pos.y)
}

/// Inverse: voxel Y becomes factory `layer`.
pub fn from_voxel(v: IVec3) -> GridPosition {
    GridPosition::with_layer(v.x, v.z, v.y)
}
````

### 4. How to use it in a system

Gameplay systems **only** touch `GridPosition` and `SpatialIndex`. They do not know which renderer is active.

````rust
// ...existing code...
use crate::spatial::{GridPosition, SpatialIndex};

fn place_power_pole(
    mut commands: Commands,
    mut index: ResMut<SpatialIndex>,
    click: Res<ButtonInput<MouseButton>>,
    // ... raycasting to find tile under cursor, then:
) {
    let pos = GridPosition::new(5, 3);
    let entity = commands.spawn((
        pos,
        PowerPole::<Electricity>::default(),
        Name::new("Small Electric Pole"),
    )).id();

    index.insert(entity, pos, &Footprint::SINGLE);
}
````

If the `bevy_ecs_tilemap` feature is enabled, a separate **visual sync system** (running in `PostUpdate`) reads `GridPosition` and spawns/updates the actual `TilePos` entities using the adapter functions above.

### 5. Why this works for "any other" tilemap crate

Because you never let a tilemap crate dictate your internal coordinate type. The contract is:

1. Your plugin owns `GridPosition` and `SpatialIndex`.
2. A tilemap crate owns the visual representation.
3. An adapter converts between the two at the rendering boundary.

When you want to add `bevy_fast_tilemap`, `bevy_tileset`, or even a custom hex grid later, you only write a new `#[cfg(feature = "...")]` module with two conversion functions. No factory logic changes.

### Recommended next step

Implement the core `GridPosition` + `SpatialIndex` + `Footprint` first (no features enabled). Once gameplay systems can answer "what is at tile (5, 3)?", enable one adapter feature (e.g., `bevy_ecs_tilemap`) and write a single `sync_factory_to_tilemap` system so you can see the buildings render. The factory simulation will not care which feature flag is on.