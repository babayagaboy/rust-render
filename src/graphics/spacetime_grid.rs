use std::ffi::c_void;
use std::mem;
use std::ptr;

use glam::Mat4;

use crate::graphics::shader::Shader;

pub struct SpacetimeGrid {
    shader: Shader,
    vao: u32,
    vbo: u32,
    vertex_count: i32,
}

impl SpacetimeGrid {
    pub fn new() -> Self {
        let vertex_source = include_str!("../../assets/shaders/grid.vert");

        let fragment_source = include_str!("../../assets/shaders/grid.frag");

        let shader = Shader::new(vertex_source, fragment_source);

        // A finite 12 x 12 grid below the black hole.
        const HALF_SIZE: f32 = 6.0;
        const CELLS: usize = 32;

        let mut vertices: Vec<f32> = Vec::new();

        let spacing = 2.0 * HALF_SIZE / CELLS as f32;

        // Each grid cell edge is represented by GL_LINES.
        // Vertex format: x, y, z, brightness.
        for iz in 0..=CELLS {
            let z = -HALF_SIZE + iz as f32 * spacing;

            for ix in 0..CELLS {
                let x0 = -HALF_SIZE + ix as f32 * spacing;
                let x1 = x0 + spacing;

                push_vertex(&mut vertices, x0, z);
                push_vertex(&mut vertices, x1, z);
            }
        }

        for ix in 0..=CELLS {
            let x = -HALF_SIZE + ix as f32 * spacing;

            for iz in 0..CELLS {
                let z0 = -HALF_SIZE + iz as f32 * spacing;
                let z1 = z0 + spacing;

                push_vertex(&mut vertices, x, z0);
                push_vertex(&mut vertices, x, z1);
            }
        }

        let vertex_count = (vertices.len() / 4) as i32;

        let mut vao = 0;
        let mut vbo = 0;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);

            gl::BindVertexArray(vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );

            let stride = (4 * mem::size_of::<f32>()) as i32;

            // Position: xyz
            gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, stride, ptr::null());
            gl::EnableVertexAttribArray(0);

            // Brightness: one float
            gl::VertexAttribPointer(
                1,
                1,
                gl::FLOAT,
                gl::FALSE,
                stride,
                (3 * mem::size_of::<f32>()) as *const c_void,
            );
            gl::EnableVertexAttribArray(1);

            gl::BindVertexArray(0);
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        }

        Self {
            shader,
            vao,
            vbo,
            vertex_count,
        }
    }

    pub fn render(&self, view_projection: &Mat4) {
        self.shader.bind();

        self.shader.set_mat4("u_view_projection", view_projection);

        unsafe {
            gl::BindVertexArray(self.vao);

            gl::DrawArrays(gl::LINES, 0, self.vertex_count);

            gl::BindVertexArray(0);
        }
    }
}

// Visualization-only gravity well.
// Strongest depression is directly below the hole.
fn grid_height(x: f32, z: f32) -> f32 {
    let r2 = x * x + z * z;

    let base_height = -3.0;
    let depth = 2.0;
    let spread = 6.0;

    base_height - depth * (-r2 / spread).exp()
}

fn push_vertex(vertices: &mut Vec<f32>, x: f32, z: f32) {
    let y = grid_height(x, z);

    let r = (x * x + z * z).sqrt();

    // Fade distant grid lines.
    let brightness = (1.0 - r / 9.0).clamp(0.15, 1.0);

    vertices.extend_from_slice(&[x, y, z, brightness]);
}

impl Drop for SpacetimeGrid {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}
