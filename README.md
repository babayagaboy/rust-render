# rust-render

A real-time black hole renderer written in Rust and GLSL. Fly around a Schwarzschild black hole, view its glowing accretion disk from different angles, and move a background light to see how gravity bends its image.

Rust runs the window, camera, and controls. An OpenGL fragment shader traces a curved light ray for each pixel. The wireframe grid beneath the black hole gives you a visual reference as you move.

![Final build showing a blue accretion disk, orange arcs from the lensed background light, and the wireframe grid](docs/images/final-build.png)

## Contents

- [Build and run](#build-and-run)
- [Controls and settings](#controls-and-settings)
  - [Black Hole Laboratory GUI](#black-hole-laboratory-gui)
- [Experiments to try](#experiments-to-try)
- [How the renderer works](#how-the-renderer-works)
- [Project layout](#project-layout)
- [Tests and troubleshooting](#tests-and-troubleshooting)
- [Screenshot gallery](#screenshot-gallery)

## Build and run

The application requests **OpenGL 3.3 Core** and explicitly selects GLFW's **X11** backend. Use a graphical Linux session with an X11 display, or run the Linux build on Windows through **WSL 2 with WSLg**.

### 1. Install the system dependencies

On Ubuntu or Debian, run these commands in a Linux terminal. On Windows, open your Ubuntu terminal in WSL for this and the following steps. See [Microsoft's WSL GUI setup guide](https://learn.microsoft.com/en-us/windows/wsl/tutorials/gui-apps) if you need to set up WSLg.

```bash
sudo apt update
sudo apt install git curl build-essential cmake pkg-config \
  xorg-dev libwayland-dev libxkbcommon-dev libgl1-mesa-dev mesa-utils
```

GLFW's enabled build features can require both X11 and Wayland development libraries on Linux. At runtime the app selects X11. The `mesa-utils` package provides `glxinfo` to check your OpenGL context. See the [GLFW compilation guide](https://www.glfw.org/docs/3.4/compile.html#compile_deps).

### 2. Install Rust and Cargo

The project uses the Rust 2024 edition. Use a current stable Rust toolchain. If Rust is already installed in your Linux environment, check it with `rustc --version` and `cargo --version`. Otherwise, install it with [rustup](https://rustup.rs/).

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

### 3. Clone and launch

```bash
git clone https://github.com/babayagaboy/rust-render.git
cd rust-render
cargo run --release --locked
```

If you already have the repository, open its root directory, where `Cargo.toml` is, and run the Cargo command there. In WSL, an existing checkout at `C:\ubuntu\rust-render` is available at `/mnt/c/ubuntu/rust-render`.

The first build fetches the locked dependencies and compiles the project. The app opens a **1280 × 720** window titled **rust-render**. The camera starts slightly above the disk and faces the origin. Click the title bar of **Black Hole Laboratory** to open the controls.

To compile the release binary without opening a window, run this command.

```bash
cargo build --release --locked
```

The executable is written to `target/release/rust-render`. Use `cargo run --release --locked` to launch it with the shared-library search path Cargo supplies for GLFW.

Shaders are embedded in the binary at build time with `include_str!`. Cargo rebuilds the executable when you change an embedded shader, and the OpenGL driver compiles the embedded GLSL when the application starts.

## Controls and settings

### Camera

| Input | Action |
| --- | --- |
| `W` / `S` | Move forward or backward along the viewing direction. Looking down or up also changes your altitude as you move. |
| `A` / `D` | Strafe left or right. |
| Arrow keys | Turn left or right and look up or down. |
| `Tab` | Toggle cursor visibility. Bring the cursor back to use the panel. |
| Left-click in the scene | Hide and recenter the cursor when the click lands outside the UI. Use the arrow keys to look around. |
| `Esc` | Close the window. |

### Black Hole Laboratory GUI

Click the **Black Hole Laboratory** title bar to expand the panel. Drag a slider to see its effect on the scene. The screenshot shows the background light enabled. Gravity bends its image into the orange arcs behind the blue accretion disk.

![Expanded Black Hole Laboratory panel beside the blue accretion disk and orange arcs from the background light](docs/images/controls-example.png)

- **Geometry** changes the black hole's size and the strength of light bending. Watch the horizon, photon sphere, and ISCO readouts update as you drag **Mass**.
- **Geodesic Integration** controls how the renderer traces light. **Maximum RK45 Steps** sets the iteration budget per ray, and **Spatial Step Factor** helps set how far each integration step can go. Compare the edges of the shadow when you change these settings.
- **Disk Physics** controls the disk's temperature through **Physical Mass** and **Eddington Ratio**. In **Display**, use **Disk Exposure** to adjust the brightness on screen while keeping the temperature fixed.
- **Background Light Source** lets you toggle the orange emitter, move it with **Light X**, **Light Y**, and **Light Z**, and resize it with **Light Radius**. Move **Light X** slowly to see how the arcs change as the emitter moves behind the black hole.
- **Reset All** restores the panel defaults. Scroll to the bottom of the panel if the button is out of view.

#### Settings reference

| Setting | Default | Range | What it changes |
| --- | --- | --- | --- |
| **Mass** | 0.5 | 0.1–1.5 | Geometry mass `M`. Sets the length scale for the horizon, light bending, and disk radii. |
| **Maximum RK45 Steps** | 800 | 100–1200 | Maximum outer integration iterations per ray. Rays can finish early, and an iteration can retry a step. |
| **Spatial Step Factor** | 0.025 | 0.005–0.12 | Controls the starting step and contributes to the local step-size cap. The integrator also adjusts the step based on its error estimate. |
| **Physical Mass (million Msun)** | 50 | 0.1–1000 | Black hole mass in millions of solar masses for the disk temperature model. Higher values cool the disk at a fixed Eddington ratio and radius measured in units of `M`. |
| **Eddington Ratio** | 0.10 | 0.001–1.0 | Relative accretion level used by the temperature model. Raising it heats the disk at fixed physical mass. |
| **Disk Exposure** | 0.40 | 0.05–2.0 | Display brightness for the disk through tone mapping. |
| **Enable background light** | Off | On / Off | Adds a circular emitter that lets you see how the black hole redirects light from behind it. |
| **Light X / Y / Z** | 6 / 0 / −18 | −8–8 / −8–8 / −40–−8 | Positions the emitter. The default camera looks roughly along negative Z, so the emitter starts behind the black hole. |
| **Light Radius** | 0.8 | 0.5–8.0 | Sets the radius of the emitter in scene units. |

The **Geometry** section also displays the areal radii of the event horizon (`2M`), photon sphere (`3M`), and innermost stable circular orbit, or ISCO (`6M`). **Reset All** restores the panel defaults. To return to the original camera pose, relaunch the app.

## Experiments to try

### 1. See the far side of the disk

Start with the default view. Look for the curved band above the dark center. As you change your viewing angle, rays can reach the far side of the disk after bending around the black hole, bringing parts of it into view above or below the shadow.

Tap the **Up Arrow** briefly so the camera faces closer to horizontal, then hold **W** for a short interval to approach at a shallower angle. Use the arrow keys to keep the black hole in frame. Compare the disk's apparent shape with the default view from above.

### 2. Move a light behind the black hole

1. Check **Enable background light** in the **Black Hole Laboratory** panel.
2. Keep **Light Z** near `-18` and set **Light Radius** to roughly `2.0` so the target is easier to spot.
3. Slowly drag **Light X** from `6` toward `0`. Try adjusting **Light Y** above and below `0` to compensate for the camera's starting tilt.
4. Watch for stretching or arcs near the shadow as the light, black hole, and camera line up. The alignment and parts of the disk in the foreground can change how much of the light is visible.
5. Toggle the light off and on to distinguish the background image from the disk.

### 3. Compare disk temperature, exposure, and geometry

1. Select **Reset All** and keep the camera still.
2. Raise **Eddington Ratio** from `0.10` to `0.30` and observe the disk's brightness and color.
3. Return the ratio to `0.10`, then raise **Physical Mass** from `50` to `200` million solar masses. The temperature model cools the disk while its geometric radii stay fixed.
4. Change **Disk Exposure** to see how display brightness changes at a fixed temperature.
5. Try changing **Mass** from `0.5` to `0.8`. The radii shown in the panel grow, and the change in lensing is visible in the rendered scene.

### 4. Compare integration settings

Keep the camera and lighting fixed. Lower **Maximum RK45 Steps** to `100`, then compare the shadow and disk edges with the default `800`. If a ray runs out of iterations before finding a hit or escaping, the shader leaves that pixel transparent so the grid or clear color shows through. Try a **Spatial Step Factor** of `0.01` and see whether the image changes at the same step budget. A smaller factor can give the solver more resolution along a ray while requiring more iterations to finish it.

## How the renderer works

### 1. Rust drives the frame

[`main.rs`](src/main.rs) calls `app::run()`. [`app.rs`](src/app.rs) opens the window, makes the OpenGL context current, loads the OpenGL functions, and initializes Dear ImGui. Each frame it polls inputs, measures elapsed time, updates the camera, draws the scene, draws the UI, and swaps the buffers. The scene pass reads the latest control values at the beginning of the next frame after a slider changes.

Camera movement scales with elapsed time `dt`, so changing frame rate has less effect on how far you move per second. The camera stores its position and direction and builds a view matrix with `glam`. This is the forward movement method in [`camera.rs`](src/graphics/camera.rs).

```rust
pub fn move_forward(&mut self, dt: f32) {
    self.position += self.front * self.speed * dt;
}
```

### 2. OpenGL draws the grid and launches the ray-tracing pass

[`renderer.rs`](src/graphics/renderer.rs) builds a perspective matrix with a 60-degree vertical field of view and computes the inverse of `projection * view`. The regular matrix projects world positions onto the screen for the grid. The inverse takes screen positions back into world space for the ray tracer.

```rust
let view_projection = projection * view;
let inverse_view_projection = view_projection.inverse();
```

The renderer first draws the grid with depth testing, then blends a full-screen triangle over it with depth testing disabled. The triangle's vertices at `(-1, -1)`, `(3, -1)`, and `(-1, 3)` cover the viewport and run the fragment shader across the screen. Pixels with a disk, light, or capture hit are opaque. Transparent pixels leave the grid and clear color visible. The grid is a fixed, curved wireframe mesh drawn by [`spacetime_grid.rs`](src/graphics/spacetime_grid.rs). Its height comes from a Gaussian depression, and it remains the same shape when you change the geometry mass.

### 3. The fragment shader reconstructs a ray for each pixel

[`triangle.frag`](assets/shaders/triangle.frag) maps the pixel's interpolated UV to normalized device coordinates. It unprojects one point on the near plane and one on the far plane, then uses their difference as the viewing direction. The camera position is the ray origin. Tracing backward from the camera allows the shader to find the scene color that reaches that pixel.

```glsl
vec2 ndc = 2.0 * v_uv - 1.0;
vec4 near_point = u_inverse_view_projection * vec4(ndc, -1.0, 1.0);
vec4 far_point = u_inverse_view_projection * vec4(ndc, 1.0, 1.0);
near_point /= near_point.w;
far_point /= far_point.w;
vec3 rd = normalize(far_point.xyz - near_point.xyz);
FragColor = trace(u_camera_position, rd);
```

### 4. Gravity bends the path

The geometry assumes a non-rotating, uncharged Schwarzschild black hole. The shader traces in Cartesian isotropic coordinates, where `rho = length(position)`. The areal radius `R`, used for familiar distances such as the ISCO, is `rho * (1 + M / (2 * rho))²`. This is why the horizon appears in the UI as `R = 2M` while the shader uses a capture threshold just outside `rho = M / 2`.

The optical index in these coordinates is `n = (1 + M / (2 * rho))³ / (1 - M / (2 * rho))`. The shader uses the gradient of `log(n)` to turn the ray. It projects away the gradient component parallel to the ray so the direction change is perpendicular to the current direction.

```glsl
Ray derivative(Ray r, float mass)
{
    vec3 gradient = grad_log_index(r.pos, mass);
    vec3 acceleration = gradient - r.dir * dot(r.dir, gradient);
    return make_ray(r.dir, acceleration);
}
```

The adaptive **Dormand–Prince RK45** solver estimates local error by comparing fourth- and fifth-order solutions. Accepted steps advance the ray and check for the closest intersection along that segment. Rejected steps retry with a smaller distance. The shader checks the impact parameter for numerical drift and uses the critical value `3√3 M` to recognize inward rays already inside the photon sphere that will be captured. The visible shadow comes from captured viewing directions. Its apparent size depends on how light travels from the camera, while the horizon is a radius in the geometry.

### 5. The first hit determines the pixel color

| Ray outcome | Rendering result |
| --- | --- |
| Captured by the black hole | Opaque black. |
| Crosses the disk plane at an areal radius between `6M` and `12M` | Disk color computed at the hit point. |
| Intersects the enabled circular emitter | A warm light color that fades near the emitter's edge. |
| Escapes the near region | The shader checks for a distant emitter hit along a straight continuation. A miss is transparent. |
| Fails an integration check or exhausts its budget | Transparent, revealing the grid or clear color. |

At a disk hit, the shader estimates temperature with a zero-torque thin-disk flux profile. The flux vanishes at the inner edge and falls off at large radius after reaching a peak. The shader applies a frequency shift `g` to the blackbody temperature, combining gravitational redshift with the Doppler effect of the orbiting gas. This can make one side of the disk brighter than the other. It samples 13 wavelengths between 390 and 750 nm, estimates CIE XYZ color from the spectrum, converts to linear RGB, and tone-maps the result for display.

```glsl
float observed_temperature = thin_disk_temperature(R, mass) * g;
vec3 radiance = blackbody_linear_rgb(observed_temperature);
return to_display(radiance, max(u_exposure, 0.0) * 0.012);
```

The model uses a geometrically thin emitting surface between `6M` and `12M` and circular gas orbits around a non-spinning black hole. The grid and background emitter are visualization aids. Ray intersection tests approximate each accepted step with a straight segment, so the integration settings matter most near fine features such as the shadow edge.

## Project layout

| Path | Role |
| --- | --- |
| [`Cargo.toml`](Cargo.toml) | Package metadata and dependencies. |
| [`src/main.rs`](src/main.rs) | Binary entry point. |
| [`src/app.rs`](src/app.rs) | GLFW/OpenGL setup, input handling, and frame loop. |
| [`src/graphics/camera.rs`](src/graphics/camera.rs) | Camera pose, movement, and view matrix. |
| [`src/graphics/renderer.rs`](src/graphics/renderer.rs) | Render passes, OpenGL geometry buffers, and shader uniforms. |
| [`src/graphics/shader.rs`](src/graphics/shader.rs) | OpenGL shader compilation, linking, and uniform helpers. |
| [`src/graphics/spacetime_grid.rs`](src/graphics/spacetime_grid.rs) | Grid mesh generation and rendering. |
| [`src/ui/mod.rs`](src/ui/mod.rs) | Black Hole Laboratory panel and settings. |
| [`assets/shaders/triangle.vert`](assets/shaders/triangle.vert) | Full-screen triangle and UV generation. |
| [`assets/shaders/triangle.frag`](assets/shaders/triangle.frag) | Curved-ray integration, intersections, and shading. |
| [`assets/shaders/grid.vert`](assets/shaders/grid.vert) and [`grid.frag`](assets/shaders/grid.frag) | Grid projection and color. |
| [`tests/schwarzschild_geometry.rs`](tests/schwarzschild_geometry.rs) | Numerical tests for the ray geometry. |

The main Rust crates are `glfw` for the window and input, `gl` for OpenGL function bindings, `glam` for vector and matrix math, and `imgui` with `imgui-glfw-rs` for the settings panel.

## Tests and troubleshooting

```bash
cargo test --locked
```

The five geometry tests use a two-dimensional, double-precision CPU implementation with RK4. They check capture below the critical impact parameter, escape above it, numerical conservation of the impact parameter, agreement across step sizes, and the weak-field deflection approximation `4M / b`. Run the app separately to check GPU shader compilation, image output, and controls.

| Symptom | What to check |
| --- | --- |
| GLFW initialization fails or reports a missing display | Check `printenv DISPLAY`. Run from a Linux graphical session with X11 or XWayland, or from a WSL 2 distro with WSLg running. |
| The OpenGL window fails to open | Run `glxinfo -B` in the same terminal. Check the **OpenGL core profile version string** for 3.3 or higher and confirm the renderer is the GPU driver you expect. |
| The build reports missing X11 or Wayland headers | Install the development packages from [Build and run](#build-and-run), then retry the command. |
| Launching the executable directly reports missing `libglfw.so.3` | Start it with `cargo run --release --locked` so Cargo adds the GLFW library directory to the runtime search path. |
| The window opens but rendering is slow | Use the release build and check the renderer in `glxinfo -B`. A smaller window reduces the number of rays traced per frame. Lowering the step budget also limits work per pixel. |
| The dark center fills the window after moving | Move backward with `S` if you approached too closely, or relaunch to restore the starting pose. |
| The controls or cursor seem hidden | The panel starts collapsed. Press `Tab` if the cursor is hidden, then click the **Black Hole Laboratory** title bar to expand it. |

## Screenshot gallery

Save additional screenshots in `docs/images/` using the filenames below, then remove the surrounding HTML comment markers to display each image on GitHub.

### Accretion disk close-up

> Add a low-angle view that shows the lensed far side of the disk and the difference in brightness across it.

<!--
![Low-angle view of the accretion disk bending around the black hole shadow](docs/images/accretion-disk.png)
-->

### Background light lensing

> Add a frame with the background emitter close to alignment and its stretched image visible near the shadow.

<!--
![Background emitter stretched into an arc near the black hole shadow](docs/images/background-lensing.png)
-->

