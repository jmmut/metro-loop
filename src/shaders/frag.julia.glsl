#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
uniform vec2 position;
uniform float aspect_ratio;

const int max_iterations = 200;
const float divergence = 1.0; // for low max iterations and no gamma correction, a 1.5 looks more dramatic

/// complex product (imaginary numbers): (a+bi)*(c+di) = a*c - b*d + (a*d + b*c)*i
vec2 complex_product(vec2 v1, vec2 v2) {
    return vec2(v1.x*v2.x - v1.y*v2.y, v1.x*v2.y + v1.y*v2.x);
}

/// this returns an int to make further iterations maintain the color of outer patterns,
/// if it returned a float [0, 1] the colors would stretch, making more difficult to discern borders
int iterate(vec2 z, vec2 c) {
    float radius = 30.0;
    float radius_sq = radius * radius;
    for (int n=0; n<max_iterations; n++)
    {
        // z = complex_product(complex_product(z, z),z) + c;
        z = complex_product(z, z) + c;
        // z = complex_product(z, z) + c;
        if (dot(z, z) > radius_sq) {
            return n;
        }
    }

    return int(float(max_iterations) * divergence);
}

int mandelbrot_float_precision(vec2 uv) {
    // float zoom = 4.0;
    // float zoom = 2.0;
    float zoom = (position.y + 1.0)* 2.0;
    
    vec2 zoomed_uv = vec2((uv.x - 0.5)*zoom - 0.7, (uv.y- 0.5)*zoom - 0.298);

    vec2 z = vec2(0.0, 0.0);
    vec2 c = zoomed_uv;
    return iterate(z, c);
}

int julia_float_precision(vec2 uv) {
    float zoom = 1.0;

    uv.x = uv.x * aspect_ratio + 0.5 - 0.5*aspect_ratio;
    vec2 zoomed_uv = vec2((uv.x - 0.5)*zoom, (uv.y- 0.5)*zoom);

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
    float color = float(diverges) / (float(max_iterations) * divergence);
//    color = uv.y;
    color = pow(color, 2.0); // gamma correction
    vec3 res = vec3(color, color, color);
    // vec3 res = penta(uv);
    gl_FragColor = vec4(res, 1.0);
}