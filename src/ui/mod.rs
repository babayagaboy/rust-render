use imgui::{Condition, Ui};

pub fn draw(
    ui: &Ui,
    mass: &mut f32,
    steps: &mut i32,
    angular_step: &mut f32,
) {
    ui.window("controls")
        .size([360.0, 245.0], Condition::FirstUseEver)
        .position([20.0, 20.0], Condition::FirstUseEver)
        .build(|| {
            ui.text("schwarzschild black hole");
            ui.separator();

            ui.slider("mass (M)", 0.1_f32, 1.5_f32, mass);
            ui.slider("RK4 steps", 40_i32, 400_i32, steps);
            ui.slider(
                "angular step",
                0.005_f32,
                0.06_f32,
                angular_step,
            );

            ui.separator();

            ui.text(format!("event horizon: {:.3}", 2.0 * *mass));
            ui.text(format!("photon sphere: {:.3}", 3.0 * *mass));

            if ui.button("reset") {
                *mass = 0.5;
                *steps = 160;
                *angular_step = 0.03;
            }
        });
}