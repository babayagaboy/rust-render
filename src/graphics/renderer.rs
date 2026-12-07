// use std::ffi::c_void;
// use std::mem;
// use std::ptr;
// use glam::Mat4;
use crate::graphics::shader::Shader;
use glam::camera::rh::proj::opengl;
use crate::graphics::camera::Camera;

pub struct Renderer {
	shader: Shader,
	vao: u32,
	vbo: u32,
}

// VBO (Vertex Buffer Object): stores the vertex data in a GPU buffer.
// VAO (Vertex Array Object): remembers how OpenGL should interpret that data.

// fn create_cube_vertices() -> Vec<f32> {
// 	let positions: [[f32; 3]; 8] = [
// 		[-1.0, -1.0,  1.0],
// 		[ 1.0, -1.0,  1.0],
// 		[ 1.0,  1.0,  1.0],
// 		[-1.0,  1.0,  1.0],

// 		[-1.0, -1.0, -1.0],
// 		[ 1.0, -1.0, -1.0],
// 		[ 1.0,  1.0, -1.0],
// 		[-1.0,  1.0, -1.0],
// 	];

// 	let faces: [([usize; 4], [f32; 3]); 6] = [
// 		([0, 1, 2, 3], [1.0, 0.2, 0.2]), // Front
// 		([5, 4, 7, 6], [0.2, 0.5, 1.0]), // Back
// 		([4, 0, 3, 7], [0.2, 1.0, 0.4]), // Left
// 		([1, 5, 6, 2], [1.0, 0.8, 0.2]), // Right
// 		([3, 2, 6, 7], [0.8, 0.3, 1.0]), // Top
// 		([4, 5, 1, 0], [0.2, 1.0, 1.0]), // Bottom
// 	];

// 	let mut vertices = Vec::with_capacity(36 * 6);

// 	for (corners, color) in faces {
// 		// two triangles per face
// 		for i in [0, 1, 2, 0, 2, 3] {
// 			let p = positions[corners[i]];

// 			vertices.extend_from_slice(&[
// 				p[0], p[1], p[2],
// 				color[0], color[1], color[2],
// 			]);
// 		}
// 	}
// 	vertices
// }


impl Renderer {
	pub fn new() -> Self {
		// shader files are embedded into our program at compile time.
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
				(vertices.len() * std::mem::size_of::<f32>()) as isize,
				vertices.as_ptr() as *const std::ffi::c_void,
				gl::STATIC_DRAW,
			);

			gl::VertexAttribPointer(
				0,
				2,
				gl::FLOAT,
				gl::FALSE,
				(2 * std::mem::size_of::<f32>()) as i32,
				std::ptr::null(),
			);

			gl::EnableVertexAttribArray(0);

			gl::BindVertexArray(0);
			gl::BindBuffer(gl::ARRAY_BUFFER, 0);

			// we are drawing a fullscreen image, not depth-tested geometry.
			gl::Disable(gl::DEPTH_TEST);
		}
		
		Self { shader, vao, vbo }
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
	) {
		if width <= 0 || height <= 0 {
			return;
		}

		// was used to represent a cube in space via mvp

		// // creating model
		// let model = Mat4::from_rotation_y(time) * Mat4::from_rotation_x(time * 0.5);

		// view
		let view = camera.view_matrix();

		// projection in 60 degree
		let aspect = width as f32 / height as f32;

		let projection = opengl::perspective(
			60.0_f32.to_radians(),
			aspect,
			0.1,
			100.0,
		);

		// let mvp = projection * view * model;

		let inverse_view_projection = (projection * view).inverse();

		unsafe {
			gl::ClearColor(0.0, 0.0, 0.0, 1.0);
			gl::Clear(gl::COLOR_BUFFER_BIT);

			self.shader.bind();

			self.shader.set_mat4("u_inverse_view_projection", &inverse_view_projection);

			self.shader.set_vec3("u_camera_position", camera.position);

			self.shader.set_float("u_mass", mass);

			self.shader.set_int("u_steps", steps);

			self.shader.set_float("u_angular_step", angular_step);

			self.shader.set_mat4("u_inverse_view_projection", &inverse_view_projection);

			gl::BindVertexArray(self.vao);
			gl::DrawArrays(gl::TRIANGLES, 0, 3);
			gl::BindVertexArray(0);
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