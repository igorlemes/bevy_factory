/// Adapter for `bevy_simple_tilemap`.
///
/// Converts between the plugin's logical `GridPosition` and `bevy_simple_tilemap`'s
/// `IVec2` tile coordinates.
///
/// This module is only available when the `bevy_simple_tilemap` Cargo feature is enabled.
use bevy::prelude::*;

use crate::spatial::GridPosition;

/// Convert a logical `GridPosition` to a tile position.
pub fn to_tile_pos(pos: GridPosition) -> IVec2 {
    IVec2::new(pos.x, pos.y)
}

/// Convert a tile position back to a logical `GridPosition`.
pub fn from_tile_pos(pos: IVec2, layer: i32) -> GridPosition {
    GridPosition::with_layer(pos.x, pos.y, layer)
}
