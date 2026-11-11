use glam::{Mat4, Vec3};
use glam::camera::rh::view;

pub struct Camera {
	pub position: Vec3,
	pub front: Vec3,
	pub up: Vec3,
	pub speed: f32,

	pub yaw: f32, // left and right mouse mov
	pub pitch: f32, // up and down mouse mov
	pub sensitivity: f32,
}

impl Camera {
	pub fn new() -> Self {
		Self {
			position: Vec3::new(0.0, 0.0, 5.0),
			front: Vec3::new(0.0, 0.0, -1.0),
			up: Vec3::Y,
			speed: 3.0,

			yaw: -90.0,
			pitch: 0.0,
			sensitivity: 0.1,
		}
	}

	pub fn move_forward(&mut self, dt: f32) {
		self.position += self.front * self.speed * dt;
	}

	pub fn move_backward(&mut self, dt: f32) {
		self.position -= self.front * self.speed * dt;
	}

	pub fn move_right(&mut self, dt: f32) {
		let right = self.front.cross(self.up).normalize();
		self.position += right * self.speed * dt;
	}

	pub fn move_left(&mut self, dt: f32) {
		let right = self.front.cross(self.up).normalize();
		self.position -= right * self.speed * dt;
	}

	pub fn process_mouse(&mut self, dx: f32, dy: f32) {
		self.yaw += dx * self.sensitivity;
		self.pitch -= dy * self.sensitivity;

		// restrict looping camera
		self.pitch = self.pitch.clamp(-89.0, 89.0);

		let yaw = self.yaw.to_radians();
		let pitch = self.pitch.to_radians();

		let direction = Vec3::new(
			yaw.cos() * pitch.cos(),
			pitch.sin(),
			yaw.sin() * pitch.cos(),
		);

		self.front = direction.normalize();
	}

	pub fn view_matrix(&self) -> Mat4 {
		view::look_at_mat4(
			self.position,
			self.position + self.front,
			self.up,
		)
	}
}