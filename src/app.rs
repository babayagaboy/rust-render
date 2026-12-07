use crate::graphics::camera::Camera;
use crate::graphics::renderer::Renderer;

use glam::Vec3;

use imgui::Context as ImguiContext;
use imgui_glfw_rs::ImguiGLFW;

use glfw::{Action, Context, ContextCreationApi, InitHint, Key, Platform, WindowEvent, WindowHint};

pub fn run() {
    // force X11
    glfw::init_hint(InitHint::Platform(Platform::X11));

    let mut glfw = glfw::init(glfw::fail_on_errors).expect("failed to initialize GLFW");

    glfw.set_error_callback(|error, description| {
        eprintln!("GLFW ERROR {:?}: {}", error, description);
    });

    // linux hint
    glfw.window_hint(WindowHint::ContextCreationApi(ContextCreationApi::Native));

    glfw.window_hint(WindowHint::ContextVersion(3, 3));

    glfw.window_hint(WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));

    let (mut window, events) = glfw
        .create_window(1280, 720, "rust-render", glfw::WindowMode::Windowed)
        .expect("failed to create OpenGL window");

    // catch key and mouse
    window.make_current();
    window.set_key_polling(true);
    window.set_framebuffer_size_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_mouse_button_polling(true);
    window.set_focus_polling(true);
    window.set_size_polling(true);

    window.set_cursor_mode(glfw::CursorMode::Normal);

    // load OpenGL functions once the context is current.
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map_or(std::ptr::null(), |p| p as *const std::ffi::c_void)
    });

    let mut imgui = ImguiContext::create();
    imgui.set_ini_filename(None);

    let mut imgui_glfw =
        ImguiGLFW::new(&mut imgui, &mut window).expect("failed to initialize ingui");

    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    let (width, height) = window.get_framebuffer_size();

    unsafe {
        gl::Viewport(0, 0, width, height);
    }

    let renderer = Renderer::new();
    let mut camera = Camera::new();

    let mut mass: f32 = 0.5;
    let mut steps: i32 = 800;
    let mut angular_step: f32 = 0.025;

    let mut light_position = Vec3::new(6.0, 0.0, -18.0);
    let mut light_radius: f32 = 0.8;

	let mut physical_mass_msun: f32 = 50_000_000.0;
	let mut eddington_ratio: f32 = 0.10;
	let mut exposure: f32 = 0.40;

    // let (win_w, win_h) = window.get_size();
    // let center_x = win_w as f64 * 0.5;
    // let center_y = win_h as f64 * 0.5;

    // let mut first_mouse = true;

    let mut mouse_captured = false;

    let mut last_time = glfw.get_time();

    while !window.should_close() {
        glfw.poll_events();

        let current_time = glfw.get_time();
        let dt = (current_time - last_time) as f32;
        last_time = current_time;

        if window.get_key(Key::W) == Action::Press {
            camera.move_forward(dt);
        }

        if window.get_key(Key::S) == Action::Press {
            camera.move_backward(dt);
        }

        if window.get_key(Key::D) == Action::Press {
            camera.move_right(dt);
        }

        if window.get_key(Key::A) == Action::Press {
            camera.move_left(dt);
        }

        let look_speed = 90.0 * dt;
        let look_amount = look_speed / camera.sensitivity;

        if window.get_key(Key::Left) == Action::Press {
            camera.process_mouse(-look_amount, 0.0);
        }

        if window.get_key(Key::Right) == Action::Press {
            camera.process_mouse(look_amount, 0.0);
        }

        if window.get_key(Key::Up) == Action::Press {
            camera.process_mouse(0.0, -look_amount);
        }

        if window.get_key(Key::Down) == Action::Press {
            camera.process_mouse(0.0, look_amount);
        }

        for (_, event) in glfw::flush_messages(&events) {
            let captured = imgui_glfw.handle_event(&mut imgui, &event);

            if captured {
                continue;
            }

            match event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }

                WindowEvent::Key(Key::Tab, _, Action::Press, _) => {
                    mouse_captured = !mouse_captured;

                    if mouse_captured {
                        let (win_w, win_h) = window.get_size();
                        let center_x = win_w as f64 * 0.5;
                        let center_y = win_h as f64 * 0.5;

                        window.set_cursor_mode(glfw::CursorMode::Hidden);
                        window.set_cursor_pos(center_x, center_y);
                    } else {
                        window.set_cursor_mode(glfw::CursorMode::Normal);
                    }

                    // first_mouse = true;
                }

                WindowEvent::FramebufferSize(width, height) => unsafe {
                    gl::Viewport(0, 0, width, height);
                },

                WindowEvent::Focus(false) => {
                    window.set_cursor_mode(glfw::CursorMode::Normal);
                    mouse_captured = false;
                    // first_mouse = true;
                }

                WindowEvent::MouseButton(glfw::MouseButton::Button1, Action::Press, _) => {
                    let (win_w, win_h) = window.get_size();
                    let center_x = win_w as f64 * 0.5;
                    let center_y = win_h as f64 * 0.5;

                    window.set_cursor_mode(glfw::CursorMode::Hidden);
                    window.set_cursor_pos(center_x, center_y);

                    mouse_captured = true;
                    // first_mouse = true;
                }

                // WindowEvent::CursorPos(x, y) => {
                // 	window.set_cursor_mode(glfw::CursorMode::Normal);
                // }
                _ => {}
            }
        }

        // ask our renderer to draw the frame.
        let (width, height) = window.get_framebuffer_size();

        renderer.render(
            current_time as f32,
            width,
            height,
            &camera,
            mass,
            steps,
            angular_step,
            light_position,
            light_radius,
			physical_mass_msun,
			eddington_ratio,
			exposure,
        );

        // building the gui itself

        {
            let ui = imgui_glfw.frame(&mut window, &mut imgui);

            // build the controls
            crate::ui::draw(
                ui,
                &mut mass,
                &mut steps,
                &mut angular_step,
                &mut light_position,
                &mut light_radius,
				&mut physical_mass_msun,
				&mut eddington_ratio,
				&mut exposure,
            );
        }

        // finish the imgui and render it
        imgui_glfw.draw(&mut imgui, &mut window);

        // present the finished frame.
        window.swap_buffers();
    }

    // release GPU resources while the context is still alive.
    drop(renderer);
}
