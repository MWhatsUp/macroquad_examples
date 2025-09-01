use egui::epaint::{
    CircleShape, ClippedShape, Primitive, Shape, TessellationOptions, Tessellator,
    Vertex as EVertex,
};
use egui::{ClippedPrimitive, Color32, Pos2, Stroke};
use macroquad::prelude::*;

#[macroquad::main("epaint circle with macroquad")]
async fn main() {
    loop {
        clear_background(BLACK);

        // Step 1: Create a Circle shape
        let circle = Shape::Circle(CircleShape {
            center: Pos2::new(200.0, 200.0),
            radius: 100.0,
            fill: Color32::from_rgb(100, 200, 255),
            stroke: Stroke::new(2.0, Color32::WHITE),
        });

        // Step 2: Wrap into a ClippedShape
        let clipped = ClippedShape {
            clip_rect: egui::Rect::EVERYTHING,
            shape: circle,
        };

        // Step 3: Tessellate into primitives
        let mut tess = Tessellator::new(
            1.0, // pixels_per_point
            TessellationOptions::default(),
            [0; 2],     // screen size in texels (unused here)
            Vec::new(), // prepared discs (cache)
        );

        let prims: Vec<ClippedPrimitive> = tess.tessellate_shapes(vec![clipped]);

        // Step 4: Extract and draw meshes
        for prim in prims {
            if let Primitive::Mesh(mesh) = prim.primitive {
                let mq_vertices: Vec<macroquad::models::Vertex> = mesh
                    .vertices
                    .iter()
                    .map(|v: &EVertex| {
                        let c = v.color.to_array(); // [u8;4]
                        macroquad::models::Vertex {
                            position: [v.pos.x, v.pos.y, 0.0].into(),
                            uv: [v.uv.x, v.uv.y].into(),
                            color: c,
                            normal: [0.0, 0.0, 1.0, 1.0].into(),
                        }
                    })
                    .collect();

                let indices: Vec<u16> = mesh.indices.iter().map(|i| *i as u16).collect();

                let mq_mesh = Mesh {
                    vertices: mq_vertices,
                    indices,
                    texture: None,
                };

                draw_mesh(&mq_mesh);
            }
        }

        next_frame().await
    }
}
