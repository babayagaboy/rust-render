use glam::Mat4;
use std::ffi::CString;
use std::ptr;

pub struct Shader {
    pub id: u32,
}

impl Shader {
    pub fn new(vertex_source: &str, fragment_source: &str) -> Shader {
        unsafe {
            // compile vertex shader (.vert)
            let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);

            let vertex_code = CString::new(vertex_source).expect("invalid vertex shader");

            gl::ShaderSource(vertex_shader, 1, &vertex_code.as_ptr(), ptr::null());

            gl::CompileShader(vertex_shader);

            // compile fragment shader (.frag)
            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);

            let fragment_code = CString::new(fragment_source).expect("invalid fragment shader");

            gl::ShaderSource(fragment_shader, 1, &fragment_code.as_ptr(), ptr::null());

            gl::CompileShader(fragment_shader);

            // creating shader program
            let program = gl::CreateProgram();

            gl::AttachShader(program, vertex_shader);
            gl::AttachShader(program, fragment_shader);
            gl::LinkProgram(program);

            // after linking shaders we can delete them

            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            Self { id: program }
        }
    }

    pub fn set_mat4(&self, name: &str, matrix: &Mat4) {
        let name = std::ffi::CString::new(name).expect("invalid mame");
        let data = matrix.to_cols_array();

        unsafe {
            let location = gl::GetUniformLocation(self.id, name.as_ptr());

            assert!(
                location != -1,
                "Uniform '{}' not found in shader program {}",
                name.to_string_lossy(),
                self.id
            );

            gl::UniformMatrix4fv(location, 1, gl::FALSE, data.as_ptr());
        }
    }

    pub fn set_int(&self, name: &str, value: i32) {
        let name = std::ffi::CString::new(name).expect("Invalid uniform name");

        unsafe {
            let location = gl::GetUniformLocation(self.id, name.as_ptr());

            assert!(
                location != -1,
                "Uniform '{}' not found",
                name.to_string_lossy()
            );

            gl::Uniform1i(location, value);
        }
    }

    pub fn set_vec3(&self, name: &str, value: glam::Vec3) {
        let name = std::ffi::CString::new(name).expect("Invalid uniform name");

        unsafe {
            let location = gl::GetUniformLocation(self.id, name.as_ptr());

            assert!(
                location != -1,
                "Uniform '{}' not found",
                name.to_string_lossy()
            );

            gl::Uniform3f(location, value.x, value.y, value.z);
        }
    }

    pub fn bind(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }

    pub fn set_float(&self, name: &str, value: f32) {
        let name = std::ffi::CString::new(name).expect("Invalid uniform name");

        unsafe {
            let location = gl::GetUniformLocation(self.id, name.as_ptr());

            assert!(
                location != -1,
                "Uniform '{}' not found",
                name.to_string_lossy()
            );

            gl::Uniform1f(location, value);
        }
    }
}
