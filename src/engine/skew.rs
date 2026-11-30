use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::engine::tilemap::TileSet;

#[derive(Component, Debug, Clone)]
pub struct SkewQuad([Vec2; 4]);

/// Creates skewed quad with image. Corners are relative to transform.
/// Corners are bottom left, bottom right, top right, top left.
pub fn quad_bundle(
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    corners: [Vec2; 4],
    texture: Handle<Image>,
    transform: Transform,
) -> impl Bundle {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        corners.map(|corner| [corner.x, corner.y, 0.0]).to_vec(),
    );

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));

    (
        SkewQuad(corners),
        Mesh2d(meshes.add(mesh)),
        MeshMaterial2d(materials.add(ColorMaterial {
            texture: Some(texture),
            ..default()
        })),
        transform,
    )
}

/// Creates skewed quad with image. Corners are relative to transform.
/// Corners are bottom left, bottom right, top right, top left.
pub fn quad_bundle_tile(
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    corners: [Vec2; 4],
    texture: Handle<Image>,
    transform: Transform,
    pos: UVec2,
    tileset: &TileSet,
) -> impl Bundle {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        corners.map(|corner| [corner.x, corner.y, 0.0]).to_vec(),
    );

    let size = tileset.get_atlas_size().as_vec2();
    let min = (pos.as_vec2() * tileset.tilesize.as_vec2()) / size;
    let max = min + (tileset.tilesize.as_vec2() / size);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![
            [min.x, max.y],
            [max.x, max.y],
            [max.x, min.y],
            [min.x, min.y],
        ],
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));

    (
        SkewQuad(corners),
        Mesh2d(meshes.add(mesh)),
        MeshMaterial2d(materials.add(ColorMaterial {
            texture: Some(texture),
            ..default()
        })),
        transform,
    )
}

pub fn update_quads(
    q_quad: Query<(&SkewQuad, &Mesh2d), Changed<SkewQuad>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (quad, mesh) in q_quad {
        if let Some(mut mesh) = meshes.get_mut(&mesh.0)
            && let Some(VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            for (i, corner) in quad.0.iter().enumerate() {
                positions[i] = [corner.x, corner.y, 0.0];
            }
        } else {
            error!("fail");
        }
    }
}
