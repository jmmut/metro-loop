#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
//uniform float aspect_ratio;
uniform vec2 dot_size; 
uniform float value; 

/// complex product (imaginary numbers): (a+bi)*(c+di) = a*c - b*d + (a*d + b*c)*i
vec2 complex_product(vec2 v1, vec2 v2) {
    return vec2(v1.x*v2.x - v1.y*v2.y, v1.x*v2.y + v1.y*v2.x);
}

vec2 hash_(vec3 p) {
    return vec2(
            fract((p.x  + p.y * p.x * 659746.0  + p.x * p.x * p.x * 305173.0  + p.y * p.y * 173233.0  + p.z * p.z * 34343.0 + value)/10000.0),
            fract((p.x  + p.y * p.x * 659746.0  + p.x * p.x * 305173.0  + p.y * p.y * p.y * 173233.0  + p.z * p.z * 34343.0 + value)/10000.0)
    );
}
void main() {
    vec4 sampled = texture2D(Texture, uv);
//    vec2 coord = uv;
////    dot_size.x /= aspect_ratio;
//    coord *= 1.0;
//    coord /= dot_size * 1.0;
//    float p = - uv.x + uv.y * 14.1 +uv.x *uv.x* 659.3  - uv.y*uv.y * 343.8 +  uv.y * uv.x * 833.2 
//        + uv.x * uv.x * uv.x*84911.1+ uv.x * uv.x * uv.y*13146.1 - uv.x * uv.y * uv.y*93435.1;
//    
////    p = uv.x + uv.y;
////    p = uv.x;
////    float t = fract(sin(p * 3.1415) * 0.5 + 0.5 + value);
//    float t = fract(p + value);
////    float t = sin(value * 2.0 * 3.1415) * 0.5 + 0.5;
//    
    float grey = (sampled.r + sampled.g + sampled.b) / 3.0;
//    float gradients = 100.0;
//    grey = floor(grey * gradients) / gradients;
    gl_FragColor = vec4(1.0, 1.0, 1.0, grey);
//    gl_FragColor = vec4(t, 0.0, 0.0, 1.0);
}