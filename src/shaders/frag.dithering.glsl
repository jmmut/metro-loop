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
    vec4 sampled = texture2D(Texture, uv);
    vec2 coord = uv;
//    dot_size.x /= aspect_ratio;
    coord *= 1.0;
    coord /= dot_size * 3.0;
//    coord = complex_product(coord, vec2(1.0, 1.0) / sqrt(2));
//    
//    bool black_y = fract(coord.y) < 0.5;
//    bool black_x = fract(coord.x) < 0.5;
//    bool black = black_x && black_y;
    bool black_close = fract(coord.x) - fract(coord.y) >= 0.0;
    bool black_far = fract(coord.x)  + fract(coord.y) > 1.0;
    bool black = black_close != black_far;
    if (black) {
        gl_FragColor = vec4(0.0, 0.0, 0.0, sampled.a > 0.5);
    } else {
        gl_FragColor = vec4(1.0, 1.0, 1.0, 0.0);
    }
    
//    gl_FragColor = vec4(uv, 1.0, 1.0);
}