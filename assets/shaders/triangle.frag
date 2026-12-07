#version 330 core

in vec2 v_uv;
out vec4 FragColor;

uniform mat4 u_inverse_view_projection;
uniform vec3 u_camera_position;
uniform float u_mass;
uniform int u_steps;
uniform float u_angular_step;
uniform vec3 u_light_position;
uniform float u_light_radius;
uniform float u_physical_mass_msun;
uniform float u_eddington_ratio;
uniform float u_exposure;

// Turn this on only when studying lensing of the background emitter.
uniform bool u_show_background_light;

const int MAX_STEPS = 1200;
const float EPS = 0.000001;
const float TOLERANCE = 0.00005;
const vec3 SPACE_COLOR = vec3(0.002, 0.004, 0.012);

struct Ray {
    vec3 pos;
    vec3 dir;
};

Ray make_ray(vec3 pos, vec3 dir)
{
    Ray r;
    r.pos = pos;
    r.dir = dir;
    return r;
}

float areal_radius(float rho, float mass)
{
    float a = mass / (2.0 * rho);
    return rho * (1.0 + a) * (1.0 + a);
}

float lapse(float rho, float mass)
{
    float a = mass / (2.0 * rho);
    return (1.0 - a) / (1.0 + a);
}

float optical_index(float rho, float mass)
{
    float a = mass / (2.0 * rho);
    return pow(1.0 + a, 3.0) / (1.0 - a);
}

vec3 grad_log_index(vec3 pos, float mass)
{
    float rho = max(length(pos), EPS);
    float a = min(mass / (2.0 * rho), 0.99999);
    float coefficient = -(a / rho) *
        (3.0 / (1.0 + a) + 1.0 / (1.0 - a));
    return coefficient * (pos / rho);
}

Ray derivative(Ray r, float mass)
{
    vec3 gradient = grad_log_index(r.pos, mass);
    vec3 acceleration = gradient - r.dir * dot(r.dir, gradient);
    return make_ray(r.dir, acceleration);
}

Ray add_ray(Ray a, Ray b, float weight)
{
    return make_ray(a.pos + weight * b.pos, a.dir + weight * b.dir);
}

// Dormand-Prince 5(4) produces an embedded local-error estimate.
void rk45(Ray s, float mass, float h, out Ray next, out float error)
{
    Ray k1 = derivative(s, mass);
    Ray k2 = derivative(add_ray(s, k1, h * (1.0 / 5.0)), mass);
    Ray k3 = derivative(add_ray(add_ray(s, k1, h * 3.0 / 40.0),
                                k2, h * 9.0 / 40.0), mass);
    Ray k4 = derivative(add_ray(add_ray(add_ray(s,
        k1, h * 44.0 / 45.0), k2, -h * 56.0 / 15.0),
        k3, h * 32.0 / 9.0), mass);
    Ray k5 = derivative(add_ray(add_ray(add_ray(add_ray(s,
        k1, h * 19372.0 / 6561.0), k2, -h * 25360.0 / 2187.0),
        k3, h * 64448.0 / 6561.0), k4, -h * 212.0 / 729.0), mass);
    Ray k6 = derivative(add_ray(add_ray(add_ray(add_ray(add_ray(s,
        k1, h * 9017.0 / 3168.0), k2, -h * 355.0 / 33.0),
        k3, h * 46732.0 / 5247.0), k4, h * 49.0 / 176.0),
        k5, -h * 5103.0 / 18656.0), mass);

    Ray fifth = s;
    fifth = add_ray(fifth, k1, h * 35.0 / 384.0);
    fifth = add_ray(fifth, k3, h * 500.0 / 1113.0);
    fifth = add_ray(fifth, k4, h * 125.0 / 192.0);
    fifth = add_ray(fifth, k5, -h * 2187.0 / 6784.0);
    fifth = add_ray(fifth, k6, h * 11.0 / 84.0);

    Ray k7 = derivative(fifth, mass);

    Ray fourth = s;
    fourth = add_ray(fourth, k1, h * 5179.0 / 57600.0);
    fourth = add_ray(fourth, k3, h * 7571.0 / 16695.0);
    fourth = add_ray(fourth, k4, h * 393.0 / 640.0);
    fourth = add_ray(fourth, k5, -h * 92097.0 / 339200.0);
    fourth = add_ray(fourth, k6, h * 187.0 / 2100.0);
    fourth = add_ray(fourth, k7, h / 40.0);

    error = max(
        length(fifth.pos - fourth.pos) / max(mass, length(s.pos)),
        length(fifth.dir - fourth.dir)
    );
    next = make_ray(fifth.pos, normalize(fifth.dir));
}

float sphere_segment_hit(vec3 a, vec3 b, float radius)
{
    vec3 delta = b - a;
    float aa = dot(delta, delta);
    float bb = 2.0 * dot(a, delta);
    float cc = dot(a, a) - radius * radius;

    if (cc <= 0.0) return 0.0;
    if (aa < EPS * EPS) return -1.0;

    float discriminant = bb * bb - 4.0 * aa * cc;
    if (discriminant < 0.0) return -1.0;

    float t = (-bb - sqrt(discriminant)) / (2.0 * aa);
    return (t >= 0.0 && t <= 1.0) ? t : -1.0;
}

vec3 to_display(vec3 linear_rgb, float exposure)
{
    vec3 mapped = vec3(1.0) - exp(-max(linear_rgb, vec3(0.0)) * exposure);
    return pow(clamp(mapped, 0.0, 1.0), vec3(1.0 / 2.2));
}

vec3 light_color(vec3 point)
{
    float radial = length(point.xy - u_light_position.xy) /
        max(u_light_radius, 0.001);
    float fade = 1.0 - smoothstep(0.85, 1.0, radial);
    vec3 radiance = mix(vec3(1.8, 0.45, 0.08), vec3(3.0, 2.5, 1.7),
                        exp(-4.0 * radial * radial));
    return to_display(radiance * fade, 0.55);
}

float disk_flux(float R, float mass)
{
    float q = max(R / (6.0 * mass), 1.0);
    return pow(q, -3.0) * (1.0 - inversesqrt(q));
}

float gaussian(float x)
{
    return exp(-0.5 * x * x);
}

// Analytic approximation to the CIE 1931 2-degree color matching functions.
vec3 cie_xyz(float wavelength)
{
    float x1 = (wavelength - 442.0) *
        (wavelength < 442.0 ? 0.0624 : 0.0374);
    float x2 = (wavelength - 599.8) *
        (wavelength < 599.8 ? 0.0264 : 0.0323);
    float x3 = (wavelength - 501.1) *
        (wavelength < 501.1 ? 0.0490 : 0.0382);
    float y1 = (wavelength - 568.8) *
        (wavelength < 568.8 ? 0.0213 : 0.0247);
    float y2 = (wavelength - 530.9) *
        (wavelength < 530.9 ? 0.0613 : 0.0322);
    float z1 = (wavelength - 437.0) *
        (wavelength < 437.0 ? 0.0845 : 0.0278);
    float z2 = (wavelength - 459.0) *
        (wavelength < 459.0 ? 0.0385 : 0.0725);

    return vec3(
        0.362 * gaussian(x1) + 1.056 * gaussian(x2) - 0.065 * gaussian(x3),
        0.821 * gaussian(y1) + 0.286 * gaussian(y2),
        1.217 * gaussian(z1) + 0.681 * gaussian(z2)
    );
}

// Planck spectral radiance relative to 550 nm at 6500 K.
// A single global reference retains the brightness differences between pixels.
float planck_relative(float wavelength_nm, float temperature)
{
    const float C2 = 0.01438777;
    float exponent = min(
        C2 / (wavelength_nm * 1.0e-9 * max(temperature, 1.0)),
        70.0
    );
    float reference = C2 / (550.0e-9 * 6500.0);
    return pow(550.0 / wavelength_nm, 5.0) *
        (exp(reference) - 1.0) / max(exp(exponent) - 1.0, EPS);
}

vec3 blackbody_linear_rgb(float temperature)
{
    vec3 xyz = vec3(0.0);

    for (int i = 0; i < 13; ++i) {
        float wavelength_nm = 390.0 + 30.0 * float(i);
        xyz += cie_xyz(wavelength_nm) *
            planck_relative(wavelength_nm, temperature);
    }

    xyz *= 30.0 / 106.8569;

    // GLSL mat3 constructor is column-major; these are sRGB's XYZ rows
    // written as columns for correct matrix multiplication.
    mat3 xyz_to_rgb = mat3(
         3.2406, -0.9689,  0.0557,
        -1.5372,  1.8758, -0.2040,
        -0.4986,  0.0415,  1.0570
    );

    return max(xyz_to_rgb * xyz, vec3(0.0));
}

// Reference peak temperature is about 75,155 K for a 10^8 Msun hole
// at 0.1 Eddington under a Newtonian zero-torque thin-disk model.
// Mass ratios avoid floating-point overflow in the GLSL 3.30 shader.
float thin_disk_temperature(float R, float mass)
{
    const float PEAK_FLUX = 0.0566527795;
    float flux_fraction = max(disk_flux(R, mass) / PEAK_FLUX, 0.0);
    float mass_scale = 1.0e8 / max(u_physical_mass_msun, 1.0);
    float accretion_scale = max(u_eddington_ratio, 0.000001) / 0.1;
    return 75155.0 * pow(mass_scale * accretion_scale, 0.25) *
        pow(flux_fraction, 0.25);
}

vec3 disk_color(vec3 hit, float mass, float camera_lapse, float photon_b)
{
    float R = areal_radius(length(hit), mass);
    float omega = sqrt(mass / (R * R * R));

    // Static camera, circular Keplerian emitter, and backward-traced photons.
    float g = sqrt(max(1.0 - 3.0 * mass / R, EPS)) /
        max(camera_lapse * (1.0 - omega * photon_b), EPS);

    // I_nu / nu^3 is invariant: a shifted blackbody is B_nu at T_obs = g*T_em.
    // Do not multiply by another g^4 after shifting the Planck spectrum.
    float observed_temperature = thin_disk_temperature(R, mass) * g;
    vec3 radiance = blackbody_linear_rgb(observed_temperature);

    // Exposure is a display-only scale, not a physical temperature correction.
    return to_display(radiance, max(u_exposure, 0.0) * 0.012);
}

bool scene_hit(vec3 a, vec3 b, float mass, float camera_lapse,
               float photon_b, out vec4 result)
{
    float closest = 2.0;
    bool found = false;
    result = vec4(SPACE_COLOR, 0.0);

    float horizon_t = sphere_segment_hit(a, b, 0.5 * mass * 1.004);
    if (horizon_t >= 0.0) {
        closest = horizon_t;
        result = vec4(0.0, 0.0, 0.0, 1.0);
        found = true;
    }

    float dy = b.y - a.y;
    if (abs(dy) > EPS) {
        float t = -a.y / dy;
        if (t >= 0.0 && t <= 1.0 && t < closest) {
            vec3 hit = mix(a, b, t);
            float R = areal_radius(length(hit), mass);
            if (R >= 6.0 * mass && R <= 12.0 * mass) {
                closest = t;
                result = vec4(disk_color(hit, mass, camera_lapse, photon_b), 1.0);
                found = true;
            }
        }
    }

    float dz = b.z - a.z;
    if (u_show_background_light && abs(dz) > EPS) {
        float t = (u_light_position.z - a.z) / dz;
        if (t >= 0.0 && t <= 1.0 && t < closest) {
            vec3 hit = mix(a, b, t);
            if (length(hit.xy - u_light_position.xy) <= u_light_radius) {
                closest = t;
                result = vec4(light_color(hit), 1.0);
                found = true;
            }
        }
    }

    return found;
}

vec4 far_scene(vec3 ro, vec3 rd)
{
    if (u_show_background_light && abs(rd.z) > EPS) {
        float t = (u_light_position.z - ro.z) / rd.z;
        if (t > 0.0) {
            vec3 hit = ro + rd * t;
            if (length(hit.xy - u_light_position.xy) <= u_light_radius) {
                return vec4(light_color(hit), 1.0);
            }
        }
    }
    return vec4(SPACE_COLOR, 0.0);
}

bool bad_ray(Ray ray)
{
    return any(isnan(ray.pos)) || any(isinf(ray.pos)) ||
           any(isnan(ray.dir)) || any(isinf(ray.dir));
}

vec4 trace(vec3 ro, vec3 rd)
{
    float mass = max(u_mass, 0.001);
    float rho0 = length(ro);
    float capture_radius = 0.5 * mass * 1.004;

    if (rho0 <= capture_radius) {
        return vec4(0.0, 0.0, 0.0, 1.0);
    }

    float n0 = optical_index(rho0, mass);
    float camera_lapse = lapse(rho0, mass);
    float impact = n0 * length(cross(ro, rd));
    float photon_b = -n0 * cross(ro, rd).y;

    float critical = 3.0 * sqrt(3.0) * mass;
    float photon_sphere = 0.5 * mass * (2.0 + sqrt(3.0));
    float escape_radius = max(100.0 * mass, 4.0 * rho0);

    Ray ray = make_ray(ro, normalize(rd));
    float factor = clamp(u_angular_step, 0.005, 0.12);
    float h = max(0.02 * mass, factor * rho0 * 8.0);
    int budget = clamp(u_steps, 1, MAX_STEPS);

    for (int i = 0; i < MAX_STEPS; ++i) {
        if (i >= budget) break;

        float rho = length(ray.pos);
        float radial_velocity = dot(ray.pos, ray.dir);

        if (rho <= capture_radius) {
            return vec4(0.0, 0.0, 0.0, 1.0);
        }

        // The separatrix is b = 3 sqrt(3) M.
        if (rho < photon_sphere && radial_velocity < 0.0 &&
            impact < critical * (1.0 - 0.0001)) {
            return vec4(0.0, 0.0, 0.0, 1.0);
        }

        if (rho > escape_radius && radial_velocity > 0.0) {
            return far_scene(ray.pos, ray.dir);
        }

        float current_impact = optical_index(rho, mass) *
            length(cross(ray.pos, ray.dir));
        if (impact > 0.001 * mass &&
            abs(current_impact / impact - 1.0) > 0.005) {
            return vec4(SPACE_COLOR, 0.0);
        }

        float maximum_h = min(
            clamp(factor * rho * 8.0, 0.015 * mass, 3.0 * mass),
            max(0.001 * mass, 0.30 * (rho - 0.5 * mass))
        );
        h = min(h, maximum_h);

        bool accepted = false;
        for (int attempt = 0; attempt < 5; ++attempt) {
            Ray next;
            float error;
            rk45(ray, mass, h, next, error);

            if (bad_ray(next) || isnan(error) || isinf(error)) break;

            float ratio = TOLERANCE / max(error, 1.0e-10);
            float multiplier = clamp(0.9 * pow(ratio, 0.2), 0.2, 3.0);

            if (error <= TOLERANCE) {
                vec4 hit_color;
                if (scene_hit(ray.pos, next.pos, mass, camera_lapse,
                              photon_b, hit_color)) {
                    return hit_color;
                }
                ray = next;
                h *= multiplier;
                accepted = true;
                break;
            }

            h *= multiplier;
        }

        if (!accepted) return vec4(SPACE_COLOR, 0.0);
    }

    // An unresolved ray is not classified as captured.
    return vec4(SPACE_COLOR, 0.0);
}

void main()
{
    vec2 ndc = 2.0 * v_uv - 1.0;
    vec4 near_point = u_inverse_view_projection * vec4(ndc, -1.0, 1.0);
    vec4 far_point = u_inverse_view_projection * vec4(ndc, 1.0, 1.0);
    near_point /= near_point.w;
    far_point /= far_point.w;
    vec3 rd = normalize(far_point.xyz - near_point.xyz);
    FragColor = trace(u_camera_position, rd);
}
