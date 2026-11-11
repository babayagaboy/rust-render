#version 330 core // using GLSL 3.30

// in vec3 v_color;

// out vec4 FragColor;

// void main()
// {
// 	FragColor = vec4(v_color, 1.0);
// }

in vec2 v_uv;
out vec4 FragColor;

uniform mat4 u_inverse_view_projection;

const vec3 BLACK_HOLE_POS = vec3(0.0, 0.0, 0.0);
const float HORIZON_RADIUS = 1.0;


// return the closest positive intersection with a sphere
float ray_sphere(vec3 ro, vec3 rd, vec3 center, float radius)
{
	vec3 oc = ro - center;

	float b = dot(oc, rd);
	float c = dot(oc, oc) - radius * radius;

	float discriminant = b * b - c;

	if (discriminant < 0.0) {
		return -1.0;
	}

	float s = sqrt(discriminant);

	float t0 = -b - s;
	float t1 = -b + s;

	if (t0 > 0.0) return t0;
	if (t1 > 0.0) return t1;

	return -1.0;
}

void main()
{
	vec2 ndc = v_uv * 2.0 - 1.0;

	// convert the pixel position into 3D world space.
	vec4 near_point = u_inverse_view_projection * vec4(ndc, -1.0, 1.0);
	vec4 far_point = u_inverse_view_projection * vec4(ndc, 1.0, 1.0);

	near_point /= near_point.w;
	far_point /= far_point.w;

	// camera ray.
	vec3 ray_origin = near_point.xyz;
	vec3 ray_direction = normalize(
		far_point.xyz - near_point.xyz
	);

	// background color.
	vec3 color = vec3(0.008, 0.015, 0.035);

	// distance from the ray to the black hole center.
	vec3 to_hole = BLACK_HOLE_POS - ray_origin;

	float closest_t = max(
		dot(to_hole, ray_direction),
		0.0
	);

	vec3 closest_point = ray_origin + ray_direction * closest_t;

	float distance_to_center = length(
		closest_point - BLACK_HOLE_POS
	);

	// orange glow.
	float glow = exp(
		-max(distance_to_center - HORIZON_RADIUS, 0.0) * 4.0
	);

	vec3 glow_color = vec3(1.0, 0.32, 0.04);

	color += glow_color * glow * 0.65;

	// event horizon silhouette.
	float hit = ray_sphere(
		ray_origin,
		ray_direction,
		BLACK_HOLE_POS,
		HORIZON_RADIUS
	);

	if (hit >= 0.0) {
		color = vec3(0.0);
	}

	FragColor = vec4(color, 1.0);
}