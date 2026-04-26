//! Example: Rendering factory buildings with bevy_ecs_tilemap.
//!
//! This example demonstrates how to use the GridPosition adapter to sync
//! factory entities to a bevy_ecs_tilemap visual layer.
//!
//! Press Left Click to place an assembler at the tile under the cursor.
//! Press Right Click to place a belt segment.
//!
//! Run with: cargo run --example ecs_tilemap --features bevy_ecs_tilemap

use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use bevy_factory::prelude::*;
use bevy_factory::adapters::ecs_tilemap::{EcsTilemapMapping, to_tile_pos};

// --- Tile texture indices ---
const TILE_EMPTY: u32 = 0;
const TILE_ASSEMBLER: u32 = 1;
const TILE_BELT: u32 = 2;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TilemapPlugin)
        .add_plugins(FactoryPlugin)
        .insert_resource(EcsTilemapMapping {
            tilemap_entity: Entity::PLACEHOLDER,
            origin: IVec2::new(0, 0),
            map_size: UVec2::new(32, 32),
            flip_y: true,
        })
        .add_systems(Startup, setup_tilemap)
        .add_systems(Update, (handle_input, sync_factory_to_tilemap))
        .run();
}

#[derive(Component)]
struct TileVisual;

fn setup_tilemap(
    mut commands: Commands,
    mut mapping: ResMut<EcsTilemapMapping>,
    asset_server: Res<AssetServer>,
) {
    let texture_handle: Handle<Image> = asset_server.load("tiles.png");

    let map_size = TilemapSize {
        x: mapping.map_size.x,
        y: mapping.map_size.y,
    };

    let tilemap_entity = commands.spawn_empty().id();
    mapping.tilemap_entity = tilemap_entity;

    let mut tile_storage = TileStorage::empty(map_size);

    // Fill with empty tiles
    for x in 0..map_size.x {
        for y in 0..map_size.y {
            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn((
                    TileBundle {
                        position: tile_pos,
                        tilemap_id: TilemapId(tilemap_entity),
                        texture_index: TileTextureIndex(TILE_EMPTY),
                        ..default()
                    },
                    TileVisual,
                ))
                .id();
            tile_storage.set(&tile_pos, tile_entity);
        }
    }

    commands.entity(tilemap_entity).insert(TilemapBundle {
        grid_size: TilemapGridSize { x: 16.0, y: 16.0 },
        size: map_size,
        storage: tile_storage,
        texture: TilemapTexture::Single(texture_handle),
        tile_size: TilemapTileSize { x: 16.0, y: 16.0 },
        transform: Transform::from_xyz(0.0, 0.0, 0.0),
        ..default()
    });

    // Camera
    commands.spawn(Camera2d);
}

fn handle_input(
    mut commands: Commands,
    mouse_input: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mapping: Res<EcsTilemapMapping>,
    index: Res<SpatialIndex>,
) {
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };

    if let Some(cursor_pos) = window.cursor_position() {
        let world_pos = camera.viewport_to_world_2d(camera_transform, cursor_pos);
        if let Ok(world_pos) = world_pos {
            // Convert world position to grid position (assuming 16px tiles)
            let grid_x = (world_pos.x / 16.0).floor() as i32;
            let grid_y = (world_pos.y / 16.0).floor() as i32;
            let grid_pos = GridPosition::new(grid_x, grid_y);

            // Check bounds
            if grid_x < 0
                || grid_y < 0
                || grid_x >= mapping.map_size.x as i32
                || grid_y >= mapping.map_size.y as i32
            {
                return;
            }

            // Check if cell is already occupied
            if index.is_occupied(grid_pos, &Footprint::SINGLE) {
                return;
            }

            if mouse_input.just_pressed(MouseButton::Left) {
                // Place assembler
                commands.spawn((
                    grid_pos,
                    Footprint::SINGLE,
                    Assembler {
                        current_recipe: Some(RecipeId(0)),
                        progress_ticks: 0,
                        state: AssemblerState::Idle,
                    },
                    Inventory::new(100),
                    Name::new("Assembler"),
                ));
            } else if mouse_input.just_pressed(MouseButton::Right) {
                // Place belt
                commands.spawn((
                    grid_pos,
                    Footprint::SINGLE,
                    BeltSegment::new(1.0),
                    Direction::East,
                    Name::new("Belt"),
                ));
            }
        }
    }
}

fn sync_factory_to_tilemap(
    mapping: Res<EcsTilemapMapping>,
    query: Query<(Entity, &GridPosition, Option<&Assembler>, Option<&BeltSegment>), Changed<GridPosition>>,
    tile_storage_query: Query<&TileStorage>,
    mut tile_query: Query<&mut TileTextureIndex>,
) {
    let Ok(tile_storage) = tile_storage_query.get(mapping.tilemap_entity) else {
        return;
    };

    for (_entity, grid_pos, maybe_assembler, maybe_belt) in query.iter() {
        let Some(tile_pos) = to_tile_pos(&mapping, *grid_pos) else {
            continue;
        };

        let Some(tile_entity) = tile_storage.get(&tile_pos) else {
            continue;
        };

        if let Ok(mut texture) = tile_query.get_mut(tile_entity) {
            if maybe_assembler.is_some() {
                texture.0 = TILE_ASSEMBLER;
            } else if maybe_belt.is_some() {
                texture.0 = TILE_BELT;
            }
        }
    }
}
