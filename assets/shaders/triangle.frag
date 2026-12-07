#version 330 core

in vec2 v_uv;
out vec4 FragColor;

uniform mat4 u_inverse_view_projection;
uniform vec3 u_camera_position;

uniform float u_mass;
uniform int u_steps;
uniform float u_angular_step;

const int MAX_STEPS = 400;
const float EPSILON = 0.00001;

const vec3 DISK_NORMAL =
	vec3(0.0, 0.70710678, 0.70710678);

// state = (u, du/dphi), where u = 1/r.
//
// d(u)/dphi = v
// d(v)/dphi = 3*M*u*u - u

vec2 derivatives(vec2 state, float mass)
{
	float u = state.x;
	float v = state.y;

	return vec2(
		v,
		3.0 * mass * u * u - u
	);
}

// Fourth-order Runge-Kutta integration.
vec2 rk4_step(vec2 state, float mass, float h)
{
	vec2 k1 = derivatives(state, mass);

	vec2 k2 = derivatives(
		state + 0.5 * h * k1, mass
	);

	vec2 k3 = derivatives(
		state + 0.5 * h * k2, mass
	);

	vec2 k4 = derivatives(
		state + h * k3, mass
	);

	return state + (h / 6.0) *
		(k1 + 2.0*k2 + 2.0*k3 + k4);
}

// convert polar orbit coordinates back into our
// 3D scene coordinate representation.

vec3 orbit_position(
	float u,
	float phi,
	vec3 radial_axis,
	vec3 tangent_axis
) {
	float r = 1.0 / u;

	vec3 direction =
		cos(phi) * radial_axis +
		sin(phi) * tangent_axis;

	return r * direction;
}

// test whether a short trajectory segment crosses
// our tilted, infinitely thin accretion disk.

bool disk_crossing(
	vec3 a,
	vec3 b,
	float mass,
	out vec3 disk_color
) {
	float da = dot(a, DISK_NORMAL);
	float db = dot(b, DISK_NORMAL);

	if (da * db > 0.0) {
		return false;
	}

	float denominator = da - db;

	if (abs(denominator) < EPSILON) {
		return false;
	}

	float t = da / denominator;

	if (t < 0.0 || t > 1.0) {
		return false;
	}

	vec3 hit = mix(a, b, t);
	float radius = length(hit);

	// illustrative disk extending from 3M to 7M.
	float inner_radius = 3.0 * mass;
	float outer_radius = 7.0 * mass;

	if (radius < inner_radius ||
		radius > outer_radius) {
		return false;
	}

	float radial = clamp(
		(radius - inner_radius) /
		(outer_radius - inner_radius),
		0.0, 1.0
	);

	vec3 hot = vec3(1.0, 0.85, 0.45);
	vec3 cool = vec3(0.9, 0.12, 0.01);

	float fade =
		smoothstep(0.0, 0.08, radial) *
		(1.0 - smoothstep(0.8, 1.0, radial));

	disk_color = mix(hot, cool, radial) *
				 (0.25 + 1.75 * fade);

	return true;
}

vec3 sky_color(vec3 direction)
{
	direction = normalize(direction);

	// Spherical coordinates of the outgoing ray.
	float longitude = atan(direction.z, direction.x);
	float latitude = asin(clamp(direction.y, -1.0, 1.0));

	vec2 grid_uv = vec2(longitude, latitude) * 8.0;

	// Alternating tiles make lensing easy to see.
	vec2 tile = floor(grid_uv);
	float checker = mod(tile.x + tile.y, 2.0);

	vec3 dark = vec3(0.01, 0.025, 0.08);
	vec3 light = vec3(0.1, 0.35, 0.65);

	return mix(dark, light, checker);
}

vec3 orbit_direction(
	vec2 state,
	float phi,
	vec3 radial_axis,
	vec3 tangent_axis
) {
	float u = state.x;
	float du = state.y;

	vec3 er =
		cos(phi) * radial_axis +
		sin(phi) * tangent_axis;

	vec3 ephi =
		-sin(phi) * radial_axis +
		 cos(phi) * tangent_axis;

	// Derivative of position with respect to phi.
	vec3 tangent =
		-du / (u * u) * er +
		1.0 / u * ephi;

	return normalize(tangent);
}

vec3 trace_geodesic(vec3 ro, vec3 rd)
{
	float mass = u_mass;
	float horizon = 2.0 * mass;

	float r0 = length(ro);

	// a static observer cannot exist at/below
	// the Schwarzschild horizon.
	if (r0 <= horizon + 0.001) {
		return vec3(0.0);
	}

	vec3 radial_axis = ro / r0;

	// initial direction as measured by a
	// local static observer.
	float radial_component = dot(rd, radial_axis);

	vec3 tangent = rd -
		radial_component * radial_axis;

	float tangent_length = length(tangent);

	float f0 = 1.0 - horizon / r0;

	// nearly radial rays need special treatment:
	// phi is a poor integration parameter when
	// angular momentum approaches zero.
	if (tangent_length < 0.005) {
   		return vec3(1.0, 0.0, 0.0); // debug color
	}
		return vec3(0.008, 0.015, 0.035);
	}

	vec3 tangent_axis = tangent / tangent_length;

	// Schwarzschild orbit initial conditions:
	// u(0) = 1/r0
	// du/dphi = -sqrt(f0) * u0 * cot(alpha)
	// alpha: local angle relative to outward radial.
	
	vec2 state = vec2(
		1.0 / r0,
		-sqrt(f0) *
		 radial_component /
		 (r0 * tangent_length)
	);

	float phi = 0.0;
	float step_size = u_angular_step;

	vec3 previous_position = ro;

	vec3 background = vec3(0.008, 0.015, 0.035);

	for (int i = 0; i < MAX_STEPS; ++i) {
		if (i >= u_steps) {
			break;
		}

		vec2 next_state =
			rk4_step(state, mass, step_size);

		float next_phi = phi + step_size;

		// u -> 0 corresponds to escape toward infinity.
		if (next_state.x <= 0.0) {
			return sky_color(
				orbit_direction(
					state,
					phi,
					radial_axis,
					tangent_axis
				)
			);
		}

		// zero or infinity
		if (isnan(next_state.x) || isinf(next_state.x)) {
			return vec3(1.0, 0.0, 1.0);
		}

		vec3 current_position = orbit_position(
			next_state.x,
			next_phi,
			radial_axis,
			tangent_axis
		);

		// check for disk emission along the curved path.
		vec3 emission;

		if (disk_crossing(
			previous_position,
			current_position,
			mass,
			emission
		)) {
			return emission;
		}

		// captured by the horizon.
		if (next_state.x >= 1.0 / horizon) {
			return vec3(0.0);
		}

		float escape_radius = max(100.0 * mass, 4.0 * r0);

		if (
			next_state.x < 1.0 / escape_radius &&
			next_state.y < 0.0
		) {
			return sky_color(
				orbit_direction(
					next_state,
					next_phi,
					radial_axis,
					tangent_axis
				)
			);
		}

		state = next_state;
		phi = next_phi;
		previous_position = current_position;
	}

	// the integration budget was exhausted.
	// diagnostic purple helps distinguish these
	// rays from genuinely captured photons.
	return vec3(0.12, 0.02, 0.17);
}

void main()
{
	vec2 ndc = v_uv * 2.0 - 1.0;

	vec4 near_point = u_inverse_view_projection *
					  vec4(ndc, -1.0, 1.0);

	vec4 far_point = u_inverse_view_projection *
					 vec4(ndc, 1.0, 1.0);

	near_point /= near_point.w;
	far_point /= far_point.w;

	vec3 ray_direction = normalize(
		far_point.xyz - near_point.xyz
	);

	vec3 color = trace_geodesic(
		u_camera_position,
		ray_direction
	);

	FragColor = vec4(color, 1.0);
}
