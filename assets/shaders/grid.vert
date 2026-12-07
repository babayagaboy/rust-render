
#version 330 core

layout (location = 0) in vec3 a_position;
layout (location = 1) in float a_brightness;

uniform mat4 u_view_projection;

out float v_brightness;

void main()
{
    v_brightness = a_brightness;

    gl_Position =
        u_view_projection *
        vec4(a_position, 1.0);
}
