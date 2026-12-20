#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
//uniform float aspect_ratio;
uniform vec2 dot_size; 

/// complex product (imaginary numbers): (a+bi)*(c+di) = a*c - b*d + (a*d + b*c)*i
vec2 complex_product(vec2 v1, vec2 v2) {
    return vec2(v1.x*v2.x - v1.y*v2.y, v1.x*v2.y + v1.y*v2.x);
}

void main() {
    vec2 coord = uv;
//    dot_size.x /= aspect_ratio;
    coord *= 2.0;
    coord /= dot_size;
    coord = complex_product(coord, vec2(1.0, 1.0) / sqrt(2));
    
    bool black_y = fract(coord.y) < 0.5;
    bool black_x = fract(coord.x) < 0.5;
    bool black = black_x && black_y;
    if (black) {
        gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);
    } else {
        gl_FragColor = vec4(1.0, 1.0, 1.0, 1.0);
    }
}