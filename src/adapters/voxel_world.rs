/// Adapter for `bevy_voxel_world`.
///
/// Converts between the plugin's logical `GridPosition` (factory floor plane)
/// and `bevy_voxel_world`'s 3D voxel coordinates.
///
/// This module is only available when the `bevy_voxel_world` Cargo feature is enabled.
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
