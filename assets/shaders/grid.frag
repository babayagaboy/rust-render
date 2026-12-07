
#version 330 core

in float v_brightness;
out vec4 FragColor;

void main()
{
    vec3 grid_color = vec3(
        0.35,
        0.55,
        0.65
    );

    FragColor = vec4(
        grid_color * v_brightness,
        1.0
    );
}
