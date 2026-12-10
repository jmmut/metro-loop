#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;

void main() {
    vec2 coords = vec2(uv) * 5.0;
    coords = fract(coords);
    float scalar = 0.0;
    float sum =  coords.x + coords.y;
    
    if ((sum) < 0.25 || sum > 1.75 || ( sum > 0.75 && sum < 1.25)) {
        scalar = 1.0;
    } else {
        scalar = 0.0;
    }
    gl_FragColor = vec4(vec3(scalar), 1.0);
//    gl_FragColor = color;
}
