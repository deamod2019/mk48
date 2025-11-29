// SPDX-FileCopyrightText: 2024 Softbear, Inc.
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::entity::EntitySubKind;
use crate::entity::EntityType;
use kodiak_common::glam::{vec2, Vec2};

/// Discrete size multiplier (powers of two) applied to backing terrain/sector grids.
pub const SIZE_FACTOR: usize = if cfg!(feature = "large-map") { 2 } else { 1 };

/// Effective world radius multiplier relative to the classic map.
pub const WORLD_RADIUS_SCALE: f32 = if cfg!(feature = "large-map") {
    1.5
} else {
    1.0
};

/// Everything with a y coordinate above this is in the arctic biome.
pub const ARCTIC: f32 = 1250.0;

/// Everything with a y coordinate below this is in the tropics biome.
pub const TROPICS: f32 = -2250.0;

/// Target square meters of world per square meter of player vision.
pub const BOAT_VISUAL_OVERLAP: f32 = 0.32;

/// Target density of crates (per square meter).
pub const CRATE_DENSITY: f32 = 1.0 / 30000.0;

/// Target density of HQ structures (per square meter).
pub const HQ_DENSITY: f32 = 1.0 / 1_000_000.0;

/// Target density of oil platforms (per square meter), tuned per world size.
pub const OIL_PLATFORM_DENSITY: f32 = if cfg!(feature = "large-map") {
    1.3 / 1_000_000.0
} else {
    1.0 / 1_000_000.0
};

/// Minimum number of pre-generated terrain chunks to keep in the pool.
pub const TERRAIN_POOL_MIN: usize = if cfg!(feature = "large-map") { 5 } else { 3 };

/// Number of top-scoring bots considered when forming alliances.
pub const BOT_ALLIANCE_CANDIDATE_COUNT: usize = if cfg!(feature = "large-map") { 12 } else { 10 };

/// Target number of bots to include in each alliance.
pub const BOT_ALLIANCE_MEMBER_COUNT: usize = if cfg!(feature = "large-map") { 6 } else { 5 };

// TODO: Would it make more sense to represent areas as [`Range<f32>`]?

/// Returns if an entity is within it's spawnable area such as ocean for dredger or arctic for icebreaker.
pub fn outside_strict_area(entity_type: EntityType, position: Vec2) -> bool {
    distance_to_strict_area_border(entity_type, position)
        .map(|d| d < 0.0)
        .unwrap_or(false)
}

/// Returns a clamped y position of an entity to it's reachable area's border.
pub fn clamp_y_to_strict_area_border(entity_type: EntityType, y: f32) -> f32 {
    strict_area_border(entity_type)
        .map(
            |(height, above)| {
                if above {
                    y.min(height)
                } else {
                    y.max(height)
                }
            },
        )
        .unwrap_or(y)
}

/// Returns the distance to the entity's reachable area's border such as distance to arctic for dredger.
/// If it's negative the entity is behind the border and should be moved.
pub fn distance_to_strict_area_border(entity_type: EntityType, position: Vec2) -> Option<f32> {
    strict_area_border(entity_type).map(|(height, above)| {
        if above {
            height - position.y
        } else {
            position.y - height
        }
    })
}

/// Returns an option containing the y position of the area's border and if it's above or below.
pub fn strict_area_border(entity_type: EntityType) -> Option<(f32, bool)> {
    Some(match entity_type.data().sub_kind {
        EntitySubKind::Dredger => (ARCTIC, true),
        EntitySubKind::Icebreaker => (ARCTIC, false),
        _ => return None,
    })
}

/// Returns the distance to the entity's spawnable area's border such as distance to arctic for dredger.
/// If it's negative the entity is behind the border and should be moved.
pub fn distance_to_soft_area_border(entity_type: EntityType, position: Vec2) -> f32 {
    let (height, above) = soft_area_border(entity_type);
    if above {
        height - position.y
    } else {
        position.y - height
    }
}

/// Returns an option containing the y position of the area's border and if it's above or below.
pub fn soft_area_border(entity_type: EntityType) -> (f32, bool) {
    match entity_type.data().sub_kind {
        EntitySubKind::Icebreaker => (ARCTIC, false),
        _ => (ARCTIC, true),
    }
}

/// Returns an option containing the normal of the area's border.
/// The normal points from the border to where it ends.
pub fn strict_area_border_normal(entity_type: EntityType) -> Option<Vec2> {
    strict_area_border(entity_type).map(|(_, above)| {
        if above {
            vec2(0.0, -1.0)
        } else {
            vec2(0.0, 1.0)
        }
    })
}
