use crate::assets::loader::AssetLoader;
use crate::assets::model::{ElementRotation, ResolvedElement, ResolvedModel};
use crate::mesh::atlas::TextureAtlas;
use crate::tint;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::collections::{HashMap, HashSet};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub tex_coords: [f32; 2],
    pub normal: [f32; 3],
    pub tint_index: i32,
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x2,
        2 => Float32x3,
        3 => Sint32,
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub tint_colors: Vec<[f32; 4]>,
}

pub fn generate_mesh(model: &ResolvedModel, loader: &AssetLoader) -> Result<(Mesh, TextureAtlas)> {
    let mut texture_ids: HashSet<String> = HashSet::new();
    for element in &model.elements {
        for face in element.faces.values() {
            texture_ids.insert(face.texture.clone());
        }
    }

    let mut textures = HashMap::new();
    for texture_id in texture_ids {
        if let Ok(img) = loader.load_texture(&texture_id) {
            textures.insert(texture_id, img);
        }
    }

    let atlas = TextureAtlas::new(textures)?;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for element in &model.elements {
        generate_element_mesh(element, &atlas, &mut vertices, &mut indices);
    }

    let mut tint_colors = Vec::new();
    for tint_source in &model.tints {
        tint_colors.push(tint::resolve_tint(tint_source, loader));
    }
    if tint_colors.is_empty() {
        tint_colors.push([1.0, 1.0, 1.0, 1.0]);
    }

    Ok((
        Mesh {
            vertices,
            indices,
            tint_colors,
        },
        atlas,
    ))
}

fn generate_element_mesh(
    element: &ResolvedElement,
    atlas: &TextureAtlas,
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
) {
    let from = Vec3::from(element.from);
    let to = Vec3::from(element.to);

    let rotation_matrix = if let Some(rot) = &element.rotation {
        compute_rotation_matrix(rot)
    } else {
        Mat4::IDENTITY
    };

    let origin = element
        .rotation
        .as_ref()
        .map(|r| Vec3::from(r.origin))
        .unwrap_or(Vec3::ZERO);

    for (face_name, face) in &element.faces {
        let (face_vertices, face_normal) = get_face_vertices(face_name, from, to);

        let uv = atlas.get_uv(&face.texture, face.uv);
        let rotated_uvs = rotate_uvs(uv, face.rotation);

        let base_index = vertices.len() as u32;

        for (i, vertex) in face_vertices.iter().enumerate() {
            let transformed = if element.rotation.is_some() {
                let centered = *vertex - origin;
                let rotated = rotation_matrix.transform_point3(centered);
                rotated + origin
            } else {
                *vertex
            };

            let transformed_normal = if element.rotation.is_some() {
                rotation_matrix.transform_vector3(face_normal).normalize()
            } else {
                face_normal
            };

            let tex_coord = match i {
                0 => [rotated_uvs[0], rotated_uvs[1]],
                1 => [rotated_uvs[2], rotated_uvs[1]],
                2 => [rotated_uvs[2], rotated_uvs[3]],
                3 => [rotated_uvs[0], rotated_uvs[3]],
                _ => [0.0, 0.0],
            };

            vertices.push(Vertex {
                position: transformed.into(),
                tex_coords: tex_coord,
                normal: transformed_normal.into(),
                tint_index: face.tintindex.unwrap_or(-1),
            });
        }

        indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }
}

fn get_face_vertices(face_name: &str, from: Vec3, to: Vec3) -> ([Vec3; 4], Vec3) {
    match face_name {
        "up" => (
            [
                Vec3::new(from.x, to.y, from.z),
                Vec3::new(to.x, to.y, from.z),
                Vec3::new(to.x, to.y, to.z),
                Vec3::new(from.x, to.y, to.z),
            ],
            Vec3::Y,
        ),
        "down" => (
            [
                Vec3::new(from.x, from.y, to.z),
                Vec3::new(to.x, from.y, to.z),
                Vec3::new(to.x, from.y, from.z),
                Vec3::new(from.x, from.y, from.z),
            ],
            Vec3::NEG_Y,
        ),
        "north" => (
            [
                Vec3::new(to.x, to.y, from.z),
                Vec3::new(from.x, to.y, from.z),
                Vec3::new(from.x, from.y, from.z),
                Vec3::new(to.x, from.y, from.z),
            ],
            Vec3::NEG_Z,
        ),
        "south" => (
            [
                Vec3::new(from.x, to.y, to.z),
                Vec3::new(to.x, to.y, to.z),
                Vec3::new(to.x, from.y, to.z),
                Vec3::new(from.x, from.y, to.z),
            ],
            Vec3::Z,
        ),
        "east" => (
            [
                Vec3::new(to.x, to.y, to.z),
                Vec3::new(to.x, to.y, from.z),
                Vec3::new(to.x, from.y, from.z),
                Vec3::new(to.x, from.y, to.z),
            ],
            Vec3::X,
        ),
        "west" => (
            [
                Vec3::new(from.x, to.y, from.z),
                Vec3::new(from.x, to.y, to.z),
                Vec3::new(from.x, from.y, to.z),
                Vec3::new(from.x, from.y, from.z),
            ],
            Vec3::NEG_X,
        ),
        _ => (
            [Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO],
            Vec3::Y,
        ),
    }
}

fn compute_rotation_matrix(rotation: &ElementRotation) -> Mat4 {
    let angle_rad = rotation.angle.to_radians();

    match rotation.axis.as_str() {
        "x" => Mat4::from_rotation_x(angle_rad),
        "y" => Mat4::from_rotation_y(angle_rad),
        "z" => Mat4::from_rotation_z(angle_rad),
        _ => Mat4::IDENTITY,
    }
}

fn rotate_uvs(uv: [f32; 4], rotation: i32) -> [f32; 4] {
    let (u0, v0, u1, v1) = (uv[0], uv[1], uv[2], uv[3]);

    match rotation {
        90 => [u0, v1, u1, v0],
        180 => [u1, v1, u0, v0],
        270 => [u1, v0, u0, v1],
        _ => [u0, v0, u1, v1],
    }
}
