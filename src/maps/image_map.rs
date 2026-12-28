use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    assets::asset_paths::native_path,
    physics::{
        collisions::SpatialGrid,
        components::{Position, RectCollider, Rotation},
    },
};

const TILE_SIZE: u32 = 320;

#[derive(Deserialize)]
struct MapDefinition {
    image: String,
    columns: u32,
    rows: u32,
    #[serde(default)]
    colliders: Vec<MapCollider>,
}

#[derive(Deserialize)]
struct MapCollider {
    corners: [[f32; 2]; 4],
}

fn normalize_asset_rel_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::RootDir | Component::Prefix(_) => {}
        }
    }
    out
}

fn collider_rect_from_corners(corners: [Vec2; 4]) -> Option<(Vec2, Vec2, f32)> {
    if corners.iter().any(|p| !p.is_finite()) {
        return None;
    }

    let edge_a = corners[1] - corners[0];
    let edge_b = corners[2] - corners[1];
    let len_a = edge_a.length();
    let len_b = edge_b.length();

    if len_a <= f32::EPSILON || len_b <= f32::EPSILON {
        return None;
    }

    let axis_x = edge_a / len_a;
    let axis_y = edge_b / len_b;
    if axis_x.perp_dot(axis_y).abs() < 1e-3 {
        return None;
    }

    let center = corners.iter().copied().sum::<Vec2>() * 0.25;
    let mut min_proj = Vec2::splat(f32::INFINITY);
    let mut max_proj = Vec2::splat(f32::NEG_INFINITY);
    for corner in corners {
        let rel = corner - center;
        let proj = Vec2::new(rel.dot(axis_x), rel.dot(axis_y));
        min_proj = min_proj.min(proj);
        max_proj = max_proj.max(proj);
    }

    let half_size = (max_proj - min_proj) * 0.5;
    if !half_size.is_finite() || half_size.min_element() <= 0.0 {
        return None;
    }

    let radian = axis_x.y.atan2(axis_x.x);
    Some((center, half_size, radian))
}

pub(super) fn build(
    world: &mut World,
    map_entity: Entity,
    definition_path: &str,
) -> Result<(), String> {
    let rel_definition = normalize_asset_rel_path(&Path::new("maps").join(definition_path));
    let native_definition_path = native_path(["assets", "maps", definition_path]);

    let contents = fs::read_to_string(&native_definition_path)
        .map_err(|error| format!("{}: {error}", native_definition_path.display()))?;
    let definition: MapDefinition = serde_json::from_str(&contents)
        .map_err(|error| format!("{}: {error}", native_definition_path.display()))?;

    if definition.columns == 0 || definition.rows == 0 {
        return Err("map columns and rows must be greater than zero".into());
    }

    let tile_count = definition
        .columns
        .checked_mul(definition.rows)
        .ok_or_else(|| "map tile count overflow".to_string())?;
    let width = definition
        .columns
        .checked_mul(TILE_SIZE)
        .ok_or_else(|| "map width overflow".to_string())?;
    let height = definition
        .rows
        .checked_mul(TILE_SIZE)
        .ok_or_else(|| "map height overflow".to_string())?;

    let definition_dir = rel_definition.parent().unwrap_or_else(|| Path::new("maps"));
    let image_asset_path = normalize_asset_rel_path(&definition_dir.join(&definition.image));

    let width_f = width as f32;
    let height_f = height as f32;
    let tile_f = TILE_SIZE as f32;

    if let Some(mut grid) = world.get_resource_mut::<SpatialGrid>() {
        let interior_size = Vec2::new(width_f - 2.0 * tile_f, height_f - 2.0 * tile_f);
        grid.set_size(interior_size.max(Vec2::splat(1.0)));
    }

    world.resource_scope(|world, mut layouts: Mut<Assets<TextureAtlasLayout>>| {
        let asset_server = world.resource::<AssetServer>();
        let image: Handle<Image> = asset_server.load(image_asset_path);

        let columns = definition.columns;
        let rows = definition.rows;
        let mut layout = TextureAtlasLayout::new_empty(UVec2::new(width, height));

        for y in 0..rows {
            for x in 0..columns {
                let min = UVec2::new(x * TILE_SIZE, y * TILE_SIZE);
                let max = UVec2::new(min.x + TILE_SIZE, min.y + TILE_SIZE);
                layout.add_texture(URect::from_corners(min, max));
            }
        }
        let layout_handle = layouts.add(layout);

        let mut commands = world.commands();

        for index in 0..tile_count as usize {
            let x = index as u32 % columns;
            let y = index as u32 / columns;
            let center = Vec2::new(
                -width_f * 0.5 + x as f32 * tile_f + tile_f * 0.5,
                height_f * 0.5 - y as f32 * tile_f - tile_f * 0.5,
            );
            commands.spawn((
                ChildOf(map_entity),
                Sprite {
                    image: image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: layout_handle.clone(),
                        index,
                    }),
                    ..default()
                },
                Transform::from_translation(center.extend(-10.0)),
            ));
        }

        for (i, collider) in definition.colliders.iter().enumerate() {
            let corners = collider
                .corners
                .map(|[x, y]| Vec2::new(x - width_f * 0.5, height_f * 0.5 - y));

            let Some((center, half_size, radian)) = collider_rect_from_corners(corners) else {
                warn!("skipping degenerate map collider {i} in {definition_path}");
                continue;
            };

            commands.spawn((
                ChildOf(map_entity),
                Position { value: center },
                Rotation { radian },
                RectCollider { half_size },
                Transform::from_translation(center.extend(0.0))
                    .with_rotation(Quat::from_rotation_z(radian)),
            ));
        }
    });

    world.flush();

    Ok(())
}
