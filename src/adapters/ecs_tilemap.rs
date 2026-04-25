/// Adapter for `bevy_ecs_tilemap`.
///
/// Converts between the plugin's logical `GridPosition` and `bevy_ecs_tilemap`'s
/// `TilePos` / screen-space coordinates.
///
/// This module is only available when the `bevy_ecs_tilemap` Cargo feature is enabled.
use bevy::prelude::*;
use bevy_ecs_tilemap::tiles::TilePos;

use crate::spatial::GridPosition;

/// Per-layer mapping configuration.
///
/// Spawn one of these as a resource for each tilemap layer you want to sync.
#[derive(Resource, Clone, Debug)]
pub struct EcsTilemapMapping {
    /// The tilemap entity this mapping refers to.
    pub tilemap_entity: Entity,
    /// Logical (0,0) maps to this `TilePos` offset.
    pub origin: IVec2,
    /// Size of the tilemap in tiles.
    pub map_size: UVec2,
    /// If true, logical +y maps to decreasing `TilePos.y` (screen-space).
    pub flip_y: bool,
}

/// Convert a logical `GridPosition` to a `TilePos` for the given mapping.
///
/// Returns `None` if the position falls outside the tilemap bounds.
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

/// Convert a `TilePos` back to a logical `GridPosition`.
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
