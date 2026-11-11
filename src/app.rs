use crate::graphics::renderer::Renderer;

use glfw::{
    Action, Context, ContextCreationApi, InitHint,
    Key, Platform, WindowEvent, WindowHint,
};

pub fn run() {
    // force X11
    glfw::init_hint(InitHint::Platform(Platform::X11));

    let mut glfw = glfw::init(glfw::fail_on_errors)
        .expect("Failed to initialize GLFW");

    glfw.set_error_callback(|error, description| {
        eprintln!("GLFW ERROR {:?}: {}", error, description);
    });

    glfw.window_hint(WindowHint::ContextCreationApi(
        ContextCreationApi::Native,
    ));

    glfw.window_hint(WindowHint::ContextVersion(3, 3));

    glfw.window_hint(WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(
            1280,
            720,
            "rust-render",
            glfw::WindowMode::Windowed,
        )
        .expect("Failed to create OpenGL window");

    window.make_current();
    window.set_key_polling(true);
    window.set_framebuffer_size_polling(true);

    // load OpenGL functions once the context is current.
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map_or(std::ptr::null(), |p| {
                p as *const std::ffi::c_void
            })
    });

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    let (width, height) = window.get_framebuffer_size();

    unsafe {
        gl::Viewport(0, 0, width, height);
    }

    let renderer = Renderer::new();

    while !window.should_close() {
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                WindowEvent::Key(
                    Key::Escape,
                    _,
                    Action::Press,
                    _,
                ) => {
                    window.set_should_close(true);
                }

                WindowEvent::FramebufferSize(width, height) => {
                    unsafe {
                        gl::Viewport(0, 0, width, height);
                    }
                }

                _ => {}
            }
        }

        // ask our renderer to draw the frame.
        let time = glfw.get_time() as f32;
		let (width, height) = window.get_framebuffer_size();

		renderer.render(time, width, height);

        // present the finished frame.
        window.swap_buffers();
    }

    // release GPU resources while the context is still alive.
    drop(renderer);
}