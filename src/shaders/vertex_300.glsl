#version 300 es

in vec3 position;
in vec2 texcoord;
in vec4 color0;
in vec4 normal;

out lowp vec2 uv;
out lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;


void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
