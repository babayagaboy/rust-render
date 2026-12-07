use glam::camera::rh::view;
use glam::{Mat4, Vec3};

pub struct Camera {
    pub position: Vec3,
    pub front: Vec3,
    pub up: Vec3,
    pub speed: f32,

    pub yaw: f32,
    pub pitch: f32,
    pub sensitivity: f32,
}

impl Camera {
    pub fn new() -> Self {
        // Camera starts slightly above the black hole,
        // looking toward the origin.
        //
        // This lets us see the accretion disk
        // instead of looking at it edge-on.

        let position = Vec3::new(0.0, 2.0, 7.0);

        let front = (Vec3::ZERO - position).normalize();

        Self {
            position,
            front,
            up: Vec3::Y,
            speed: 3.0,

            // Angles match the initial front vector,
            // preventing mouse-look from snapping.
            yaw: -90.0,
            pitch: front.y.asin().to_degrees(),

            sensitivity: 0.1,
        }
    }

    pub fn view_matrix(&self) -> Mat4 {
        view::look_at_mat4(self.position, self.position + self.front, self.up)
    }

    pub fn move_forward(&mut self, dt: f32) {
        self.position += self.front * self.speed * dt;
    }

    pub fn move_backward(&mut self, dt: f32) {
        self.position -= self.front * self.speed * dt;
    }

    pub fn move_left(&mut self, dt: f32) {
        let right = self.front.cross(self.up).normalize();

        self.position -= right * self.speed * dt;
    }

    pub fn move_right(&mut self, dt: f32) {
        let right = self.front.cross(self.up).normalize();

        self.position += right * self.speed * dt;
    }

    pub fn process_mouse(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * self.sensitivity;
        self.pitch -= dy * self.sensitivity;

        self.pitch = self.pitch.clamp(-89.0, 89.0);

        let yaw = self.yaw.to_radians();
        let pitch = self.pitch.to_radians();

        self.front = Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize();
    }
}
