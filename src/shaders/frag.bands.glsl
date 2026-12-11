#version 100
precision lowp float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
uniform float value;
uniform float time;

const float REVOLUTION = 2.0 * 3.14159265;


float smoother(float start, float end, float t) {
    t = t * t * t * (6.0 * t * t - 15.0 * t + 10.0);
    return mix(start, end, t);
}
vec2 smoother_2(vec2 start, vec2 end, float t) {
    t = t * t * t * (6.0 * t * t - 15.0 * t + 10.0);
    return mix(start, end, t);
}
vec2 smooth_2(vec2 start, vec2 end, float t) {
    t = t * t * (3.0 - 2.0 * t);
    return mix(start, end, t);
}
vec3 smoother_3(vec3 start, vec3 end, float t) {
    t = t * t * t * (6.0 * t * t - 15.0 * t + 10.0);
    return mix(start, end, t);
}
vec2 hash_(vec3 p) {
    return vec2(
            fract((p.x  + p.y * p.x * 659746.0  + p.x * p.x * p.x * 305173.0  + p.y * p.y * 173233.0  + p.z * p.z * 34343.0 + value)/10000.0),
            fract((p.x  + p.y * p.x * 659746.0  + p.x * p.x * 305173.0  + p.y * p.y * p.y * 173233.0  + p.z * p.z * 34343.0 + value)/10000.0)
    );
}
void main() {
    vec2 distorted_coords = uv;
    float theta = time * 0.1;
    distorted_coords = vec2(
            dot(uv, vec2(-sin(theta), cos(theta))),
            dot(uv, vec2(cos(theta), sin(theta)))
    );
    vec2 noise = vec2(0.0);
//    vec2 a = vec2(noise1(uv) + 0.5);
//    vec2 sins = sin(distorted_coords * 1.0 * REVOLUTION);
//    vec2 sins_5 = sin(distorted_coords * 5.0 * REVOLUTION);
//    noise += 0.3 * sins; // fisheye
//    distorted_coords += 0.003 * sins_5; // fractal

//    float dimensions = 2.0; // make 3 for time animation
//    distorted_coords += (distorted_coords.x + distorted_coords.y ) * (sqrt(dimensions + 1.0) - 1.0) / dimensions; 
//    noise = distorted_coords;
//    vec2 p = distorted_coords + vec2(1.2, 1.1);
    float grid = 10.0;
    float time_periodicity = 1000.0;
    float t = floor(mod(time, time_periodicity));
    float t_1 = floor(mod(time + 1.0, time_periodicity));
    // TODO: mix dimensions. now there are noticeable vertical lines and also the animation starts and stop in all places at the same time.
    vec3 p_0_0 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(0.0, 0.0), t);
    vec3 p_0_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(0.0, 1.0), t);
    vec3 p_1_0 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(1.0, 0.0), t);
    vec3 p_1_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(1.0, 1.0), t);
    vec3 p_0_0_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(0.0, 0.0), t_1);
    vec3 p_0_1_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(0.0, 1.0), t_1);
    vec3 p_1_0_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(1.0, 0.0), t_1);
    vec3 p_1_1_1 = vec3(floor(((distorted_coords * grid) ) )+ vec2(2.0, 0.0) + vec2(1.0, 1.0), t_1);
    vec2 f = fract(distorted_coords * grid);
//    vec2 p_0_0 = floor(((distorted_coords * grid+ vec2(0.618, 1.618))+ vec2(1.0, 1.0) ) ) + vec2(0.0, 0.0);
//    vec2 p_0_1 = floor(((distorted_coords * grid+ vec2(0.618, 1.618))+ vec2(1.0, 1.0) ) ) + vec2(0.0, 1.0);
//    vec2 p_1_0 = floor(((distorted_coords * grid+ vec2(0.618, 1.618))+ vec2(1.0, 1.0) ) ) + vec2(1.0, 0.0);
//    vec2 p_1_1 = floor(((distorted_coords * grid+ vec2(0.618, 1.618))+ vec2(1.0, 1.0) ) ) + vec2(1.0, 1.0);
//    vec2 f = fract(distorted_coords * grid+ vec2(0.618, 1.618))/* + vec2(0.23461, 0.523756)*/;
    vec2 noise_0_0 = hash_(p_0_0);
    vec2 noise_0_1 = hash_(p_0_1);
    vec2 noise_1_0 = hash_(p_1_0);
    vec2 noise_1_1 = hash_(p_1_1);
    vec2 noise_0_0_1 = hash_(p_0_0_1);
    vec2 noise_0_1_1 = hash_(p_0_1_1);
    vec2 noise_1_0_1 = hash_(p_1_0_1);
    vec2 noise_1_1_1 = hash_(p_1_1_1);
//    vec2 noise_0_0 = (floor(distorted_coords * 5.0)+ vec2(0.0, 0.0)) / 5.0;
//    vec2 noise_0_1 = (floor(distorted_coords * 5.0)+ vec2(0.0, 1.0)) / 5.0;
//    vec2 noise_1_0 = (floor(distorted_coords * 5.0)+ vec2(1.0, 0.0)) / 5.0;
//    vec2 noise_1_1 = (floor(distorted_coords * 5.0)+ vec2(1.0, 1.0)) / 5.0;
//    vec2 f = fract(distorted_coords * 5.0);
    
    vec2 interp_x_0 = smoother_2(noise_0_0, noise_0_1, f.y);
    vec2 interp_x_1 = smoother_2(noise_1_0, noise_1_1, f.y);
    vec2 interp_0 = smoother_2(interp_x_0, interp_x_1, f.x);

    vec2 interp_x_0_1 = smoother_2(noise_0_0_1, noise_0_1_1, f.y);
    vec2 interp_x_1_1 = smoother_2(noise_1_0_1, noise_1_1_1, f.y);
    vec2 interp_1 = smoother_2(interp_x_0_1, interp_x_1_1, f.x);

    vec2 interp = smooth_2(interp_0, interp_1, fract(time));
//    vec2 interp_x_0 = mix(noise_0_0, noise_0_1, f.y);
//    vec2 interp_x_1 = mix(noise_1_0, noise_1_1, f.y);
//    vec2 interp = mix(interp_x_0, interp_x_1, f.x);
    
    noise += interp;
//    noise += interp* 2.0 - 1.0;
    
//    noise = mix(noise_0_0, noise_0_1, value);
//    noise = interp_x_0;
//    noise = interp_x_1;
//    noise = vec2(f);
//    noise = noise_0_0;
    
    float v = noise.x;
//    gl_FragColor = vec4(vec3(v * 0.5 + 0.5), 1.0);
//    gl_FragColor = vec4(vec3(v), 1.0);
//    gl_FragColor = vec4(vec2(noise * 0.5 + 0.5), 0.0, 1.0);
    gl_FragColor = vec4(vec2(noise), 0.0, 1.0);
    vec2 sins = sin((distorted_coords * vec2(0.7, 0.8) + vec2(0.05, 0.2) + 0.03 * noise) * vec2(0.0, 1.0) * REVOLUTION);
    distorted_coords += 0.1 * sins;
    distorted_coords += 0.1 * noise * value;
//    distorted_coords += 0.1 * sins * 1.0 * noise * value + 0.0 * 0.1 * noise;
    
//    distorted_coords -= vec2(0.4, 0.25);
//    distorted_coords /= 2.0;
    
    
//    distorted_coords.x -= 0.05 * (sins.y);
//    distorted_coords.y += 0.01 * sin(distorted_coords.x* 1.0 * REVOLUTION) 
//        + 0.03 * sin( 0.67 *(distorted_coords.x + distorted_coords.y) * 3.0 * REVOLUTION );
    
//    distorted_coords.x += 0.01 * sin(y_sin* 1.0* REVOLUTION );
//    distorted_coords.y += 0.01 * sin(distorted_coords.x* 1.0 * REVOLUTION ) 
//        + 0.03 * sin( 0.67 *(distorted_coords.x + distorted_coords.y) * 3.0 * REVOLUTION );
    vec2 coords = vec2(distorted_coords) * 30.0;
    coords = fract(coords);
    float sum = coords.x + coords.y;
    float scalar;
    if ((sum) < 0.25 || sum > 1.75 || ( sum > 0.75 && sum < 1.25)) {
        scalar = 1.0;
    } else {
        scalar = 0.0;
    }
    
    gl_FragColor = vec4(vec3(scalar), 1.0);
//    gl_FragColor = color;
}
