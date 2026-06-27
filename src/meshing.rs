use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use crate::chunk::{Chunk, CHUNK_SIZE_X, CHUNK_SIZE_Y, CHUNK_SIZE_Z};

const FACE_NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],  // Right (X+)
    [-1.0, 0.0, 0.0], // Left (X-)
    [0.0, 1.0, 0.0],  // Top (Y+)
    [0.0, -1.0, 0.0], // Bottom (Y-)
    [0.0, 0.0, 1.0],  // Front (Z+)
    [0.0, 0.0, -1.0], // Back (Z-)
];

fn get_block_color(block: crate::voxel::BlockType) -> [f32; 4] {
    match block {
        crate::voxel::BlockType::Grass => [0.25, 0.75, 0.15, 1.0],
        crate::voxel::BlockType::Dirt => [0.55, 0.35, 0.15, 1.0],
        crate::voxel::BlockType::Stone => [0.55, 0.55, 0.58, 1.0],
        crate::voxel::BlockType::Sand => [0.92, 0.87, 0.55, 1.0],
        crate::voxel::BlockType::Wood => [0.45, 0.28, 0.08, 1.0],
        crate::voxel::BlockType::Leaves => [0.15, 0.55, 0.12, 0.9],
        crate::voxel::BlockType::Water => [0.15, 0.45, 0.85, 0.5],
        crate::voxel::BlockType::Snow => [0.95, 0.97, 1.0, 1.0],
        crate::voxel::BlockType::Cactus => [0.2, 0.65, 0.18, 1.0],
        crate::voxel::BlockType::CoalOre => [0.2, 0.2, 0.2, 1.0],
        crate::voxel::BlockType::IronOre => [0.72, 0.58, 0.45, 1.0],
        crate::voxel::BlockType::DiamondOre => [0.3, 0.85, 0.95, 1.0],
        crate::voxel::BlockType::Planks => [0.65, 0.48, 0.28, 1.0],
        crate::voxel::BlockType::Stick => [0.45, 0.28, 0.08, 1.0],
        crate::voxel::BlockType::WoodenPickaxe => [0.55, 0.38, 0.18, 1.0],
        crate::voxel::BlockType::Bed => [0.8, 0.1, 0.1, 1.0],
        _ => [1.0, 1.0, 1.0, 1.0],
    }
}

pub fn generate_chunk_mesh(chunk: &Chunk) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut vertex_count = 0;

    // We have 3 dimensions (0=X, 1=Y, 2=Z)
    for d in 0..3 {
        let u = (d + 1) % 3;
        let v = (d + 2) % 3;
        
        let mut x = [0; 3];
        let mut q = [0; 3];
        
        let chunk_dims = [CHUNK_SIZE_X, CHUNK_SIZE_Y, CHUNK_SIZE_Z];
        
        let mut mask = vec![None; chunk_dims[u] * chunk_dims[v]];

        q[d] = 1;

        for back_face in [true, false] {
            for slice in -1..chunk_dims[d] as i32 {
                
                // Compute the mask for this slice
                let mut n = 0;
                for j in 0..chunk_dims[v] {
                    for i in 0..chunk_dims[u] {
                        x[u] = i as i32;
                        x[v] = j as i32;
                        x[d] = slice;
                        
                        let b0 = if slice >= 0 { chunk.get_block(x[0] as usize, x[1] as usize, x[2] as usize) } else { crate::voxel::BlockType::Air };
                        let b1 = if slice < chunk_dims[d] as i32 - 1 { chunk.get_block((x[0] + q[0]) as usize, (x[1] + q[1]) as usize, (x[2] + q[2]) as usize) } else { crate::voxel::BlockType::Air };

                        let is_b0_trans = b0.is_transparent() || b0 == crate::voxel::BlockType::Air;
                        let is_b1_trans = b1.is_transparent() || b1 == crate::voxel::BlockType::Air;
                        
                        // Handle water transparency rules
                        let c0 = if b0 == crate::voxel::BlockType::Water && b1 == crate::voxel::BlockType::Water { true } else { is_b0_trans };
                        let c1 = if b1 == crate::voxel::BlockType::Water && b0 == crate::voxel::BlockType::Water { true } else { is_b1_trans };

                        let mut draw0 = b0 != crate::voxel::BlockType::Air && c1 && b0 != b1;
                        let mut draw1 = b1 != crate::voxel::BlockType::Air && c0 && b0 != b1;
                        
                        if b0 == b1 {
                            draw0 = false;
                            draw1 = false;
                        }

                        if back_face {
                            mask[n] = if draw1 { Some(b1) } else { None };
                        } else {
                            mask[n] = if draw0 { Some(b0) } else { None };
                        }
                        n += 1;
                    }
                }

                // Greedily mesh the mask
                let mut i = 0;
                let mut j = 0;
                let mut n = 0;
                
                while j < chunk_dims[v] {
                    i = 0;
                    while i < chunk_dims[u] {
                        if let Some(block) = mask[n] {
                            // Compute width
                            let mut w = 1;
                            while i + w < chunk_dims[u] && mask[n + w] == Some(block) {
                                w += 1;
                            }
                            
                            // Compute height
                            let mut h = 1;
                            let mut done = false;
                            while j + h < chunk_dims[v] {
                                for k in 0..w {
                                    if mask[n + k + h * chunk_dims[u]] != Some(block) {
                                        done = true;
                                        break;
                                    }
                                }
                                if done {
                                    break;
                                }
                                h += 1;
                            }

                            // Generate Quad
                            x[u] = i as i32;
                            x[v] = j as i32;
                            
                            let mut du = [0; 3];
                            du[u] = w as i32;
                            
                            let mut dv = [0; 3];
                            dv[v] = h as i32;
                            
                            let color = get_block_color(block);
                            let normal = if back_face {
                                let mut n = [0.0; 3];
                                n[d] = -1.0;
                                n
                            } else {
                                let mut n = [0.0; 3];
                                n[d] = 1.0;
                                n
                            };

                            let slice_offset = 1;
                            
                            let bl = [x[0] as f32 + (q[0] * slice_offset) as f32, x[1] as f32 + (q[1] * slice_offset) as f32, x[2] as f32 + (q[2] * slice_offset) as f32];
                            let br = [bl[0] + du[0] as f32, bl[1] + du[1] as f32, bl[2] + du[2] as f32];
                            let tr = [bl[0] + du[0] as f32 + dv[0] as f32, bl[1] + du[1] as f32 + dv[1] as f32, bl[2] + du[2] as f32 + dv[2] as f32];
                            let tl = [bl[0] + dv[0] as f32, bl[1] + dv[1] as f32, bl[2] + dv[2] as f32];

                            // Vertex order depends on face normal
                            let (v0, v1, v2, v3) = if back_face {
                                (tl, tr, br, bl)
                            } else {
                                (bl, br, tr, tl)
                            };

                            positions.push(v0);
                            positions.push(v1);
                            positions.push(v2);
                            positions.push(v3);

                            for _ in 0..4 {
                                normals.push(normal);
                                colors.push(color);
                                uvs.push([0.0, 0.0]);
                            }

                            indices.push(vertex_count);
                            indices.push(vertex_count + 1);
                            indices.push(vertex_count + 2);
                            indices.push(vertex_count);
                            indices.push(vertex_count + 2);
                            indices.push(vertex_count + 3);

                            vertex_count += 4;

                            // Clear mask
                            for l in 0..h {
                                for k in 0..w {
                                    mask[n + k + l * chunk_dims[u]] = None;
                                }
                            }
                            
                            // Advance i
                            i += w;
                            n += w;
                        } else {
                            i += 1;
                            n += 1;
                        }
                    }
                    j += 1;
                }
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
