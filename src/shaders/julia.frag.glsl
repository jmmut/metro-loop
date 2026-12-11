#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
uniform float position_x;
uniform float position_y;
uniform float aspect_ratio;

const int max_iterations = 100;

/// complex product (imaginary numbers): (a+bi)*(c+di) = a*c - b*d + (a*d + b*c)*i
vec2 complex_product(vec2 v1, vec2 v2) {
    return vec2(v1.x*v2.x - v1.y*v2.y, v1.x*v2.y + v1.y*v2.x);
}

/// this returns an int to make further iterations maintain the color of outer patterns,
/// if it returned a float [0, 1] the colors would stretch, making more difficult to discern borders
int iterate(vec2 z, vec2 c) {
    float radius = 30.0;
    for (int n=0; n<max_iterations; n++)
    {
        // z = complex_product(complex_product(z, z),z) + c;
        z = complex_product(z, z) + c;
        // z = complex_product(z, z) + c;
        if(sqrt(z.x*z.x + z.y*z.y) > radius)
            return n;
    }

    return max_iterations;
}

int mandelbrot_float_precision(vec2 uv) {
    // float zoom = 4.0;
    // float zoom = 2.0;
    float zoom = (position_y + 1.0)* 2.0;
    
    vec2 zoomed_uv = vec2((uv.x - 0.5)*zoom - 0.7, (uv.y- 0.5)*zoom - 0.298);
    vec2 position = vec2(position_x, position_y);

    vec2 z = vec2(0.0, 0.0);
    vec2 c = zoomed_uv;
    return iterate(z, c);
}

int julia_float_precision(vec2 uv) {
    float zoom = 4.0;

    vec2 zoomed_uv = vec2((uv.x - 0.5)*zoom, (uv.y- 0.5)*zoom);
    vec2 position = vec2(position_x, position_y);

    vec2 z = zoomed_uv;
    vec2 c = position;

    return iterate(z, c);
}

vec3 penta(vec2 uv) {
    uv = uv * 2.0 - 1.0;
    uv *= 2.0;
    uv.x = uv.x * aspect_ratio;
    float radio = sqrt(uv.x * uv.x + uv.y * uv.y);
    return vec3(radio*radio);
}

void main() {
    // int diverges = mandelbrot_float_precision(uv);
    int diverges = julia_float_precision(uv);
    float color = float(diverges) / float(max_iterations);
    vec3 res = vec3(color, color, color);
    // vec3 res = penta(uv);
    gl_FragColor = vec4(res, 1.0);
}