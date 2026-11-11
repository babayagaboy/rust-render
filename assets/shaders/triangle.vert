#version 330 core // using GLSL 3.30

// receiving a vertex position form our Rust vertex buffer
// layout (location = 0) in vec3 a_position;
// layout (location = 1) in vec3 a_color;

// out vec3 v_color;

// // model * view * projection
// // model 		- the matrix
// // view  		- position the camera
// // projection	- create the perspective
// uniform mat4 u_mvp;

// void main()
// {
// 	gl_Position = u_mvp * vec4(a_position, 1.0);
// 	v_color = a_color;
// }

layout (location = 0) in vec2 a_position;

out vec2 v_uv;

void main()
{
	// convert space coordinates into UV coords
	v_uv = a_position * 0.5 + 0.5;

	// draw directly in screen space
	gl_Position = vec4(a_position, 0.0, 1.0);
}