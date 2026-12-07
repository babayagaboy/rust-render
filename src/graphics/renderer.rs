use std::ffi::c_void;
use std::mem;
use std::ptr;

use glam::camera::rh::proj::opengl;
use glam::Vec3;

use crate::graphics::camera::Camera;
use crate::graphics::shader::Shader;
use crate::graphics::spacetime_grid::SpacetimeGrid;

pub struct Renderer {
    shader: Shader,
    vao: u32,
    vbo: u32,
    grid: SpacetimeGrid,
}

impl Renderer {
    pub fn new() -> Self {
        let vertex_source = include_str!("../../assets/shaders/triangle.vert");
        let fragment_source = include_str!("../../assets/shaders/triangle.frag");
        let shader = Shader::new(vertex_source, fragment_source);

        let vertices: [f32; 6] = [
            -1.0, -1.0,
             3.0, -1.0,
            -1.0,  3.0,
        ];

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

            gl::VertexAttribPointer(
                0,
                2,
                gl::FLOAT,
                gl::FALSE,
                (2 * mem::size_of::<f32>()) as i32,
                ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            gl::BindVertexArray(0);
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        }

        let grid = SpacetimeGrid::new();

        Self {
            shader,
            vao,
            vbo,
            grid,
        }
    }

    pub fn render(
        &self,
        _time: f32,
        width: i32,
        height: i32,
        camera: &Camera,
        mass: f32,
        steps: i32,
        angular_step: f32,
        light_position: Vec3,
        light_radius: f32,
        physical_mass_msun: f32,
        eddington_ratio: f32,
        exposure: f32,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }

        let aspect = width as f32 / height as f32;
        let view = camera.view_matrix();
        let projection = opengl::perspective(
            60.0_f32.to_radians(),
            aspect,
            0.1,
            100.0,
        );

        let view_projection = projection * view;
        let inverse_view_projection = view_projection.inverse();

        unsafe {
            gl::ClearColor(0.002, 0.004, 0.012, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            gl::Disable(gl::BLEND);
            gl::Disable(gl::CULL_FACE);
            gl::Enable(gl::DEPTH_TEST);
            gl::DepthMask(gl::TRUE);
        }

        self.grid.render(&view_projection);

        unsafe {
            gl::Disable(gl::DEPTH_TEST);
            gl::DepthMask(gl::FALSE);
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }

        self.shader.bind();
        self.shader.set_mat4("u_inverse_view_projection", &inverse_view_projection);
        self.shader.set_vec3("u_camera_position", camera.position);
        self.shader.set_float("u_mass", mass);
        self.shader.set_int("u_steps", steps);
        self.shader.set_float("u_angular_step", angular_step);
        self.shader.set_vec3("u_light_position", light_position);
        self.shader.set_float("u_light_radius", light_radius);
        self.shader.set_int(
            "u_show_background_light",
            i32::from(crate::ui::background_light_enabled()),
        );
        self.shader.set_float("u_physical_mass_msun", physical_mass_msun);
        self.shader.set_float("u_eddington_ratio", eddington_ratio);
        self.shader.set_float("u_exposure", exposure);

        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
            gl::BindVertexArray(0);
            gl::Disable(gl::BLEND);
            gl::DepthMask(gl::TRUE);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}
