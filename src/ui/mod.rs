use std::sync::atomic::{AtomicBool, Ordering};

use glam::Vec3;
use imgui::{Condition, Ui};

static BACKGROUND_LIGHT_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn background_light_enabled() -> bool {
    BACKGROUND_LIGHT_ENABLED.load(Ordering::Relaxed)
}

pub fn draw(
    ui: &Ui,
    mass: &mut f32,
    steps: &mut i32,
    angular_step: &mut f32,
    light_position: &mut Vec3,
    light_radius: &mut f32,
    physical_mass_msun: &mut f32,
    eddington_ratio: &mut f32,
    exposure: &mut f32,
) {
    ui.window("Black Hole Laboratory")
        .size([390.0, 550.0], Condition::FirstUseEver)
        .position([20.0, 20.0], Condition::FirstUseEver)
        .collapsed(true, Condition::FirstUseEver)
        .build(|| {
            ui.text("Schwarzschild Black Hole");
            ui.separator();

            ui.text("Geometry");
            ui.slider("Mass", 0.1_f32, 1.5_f32, mass);
            ui.text(format!("Event horizon (areal): {:.3}", 2.0 * *mass));
            ui.text(format!("Photon sphere (areal): {:.3}", 3.0 * *mass));
            ui.text(format!("ISCO (areal): {:.3}", 6.0 * *mass));

            ui.separator();
            ui.text("Geodesic Integration");
            ui.slider("Maximum RK45 Steps", 100_i32, 1200_i32, steps);
            ui.slider("Spatial Step Factor", 0.005_f32, 0.12_f32, angular_step);

            ui.separator();
            ui.text("Disk Physics");

            let mut mass_millions = *physical_mass_msun / 1_000_000.0;
            ui.slider(
                "Physical Mass (million Msun)",
                0.1_f32,
                1000.0_f32,
                &mut mass_millions,
            );
            *physical_mass_msun = mass_millions * 1_000_000.0;

            ui.slider("Eddington Ratio", 0.001_f32, 1.0_f32, eddington_ratio);

            ui.separator();
            ui.text("Display");
            ui.slider("Disk Exposure", 0.05_f32, 2.0_f32, exposure);

            ui.separator();
            ui.text("Background Light Source");

            let mut show_light = background_light_enabled();
            if ui.checkbox("Enable background light", &mut show_light) {
                BACKGROUND_LIGHT_ENABLED.store(show_light, Ordering::Relaxed);
            }

            ui.slider("Light X", -8.0_f32, 8.0_f32, &mut light_position.x);
            ui.slider("Light Y", -8.0_f32, 8.0_f32, &mut light_position.y);
            ui.slider("Light Z", -40.0_f32, -8.0_f32, &mut light_position.z);
            ui.slider("Light Radius", 0.5_f32, 8.0_f32, light_radius);

            ui.separator();

            if ui.button("Reset All") {
                *mass = 0.5;
                *steps = 800;
                *angular_step = 0.025;
                *physical_mass_msun = 50_000_000.0;
                *eddington_ratio = 0.10;
                *exposure = 0.40;
                *light_position = Vec3::new(6.0, 0.0, -18.0);
                *light_radius = 0.8;
                BACKGROUND_LIGHT_ENABLED.store(false, Ordering::Relaxed);
            }
        });
}
