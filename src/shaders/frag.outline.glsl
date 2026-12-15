#version 130
precision lowp float;

varying vec4 color;
varying vec2 uv;
varying vec3 pos;

uniform sampler2D Texture;
uniform vec4 outline_color;
//uniform float value;

// apparently text is rendered only in the alpha channel, and both the letters and the background
// are white. This was unnecessarily hard to reverse engineer!

void main() {
    vec4 text_color = color;
    vec2 screen = vec2(textureSize(Texture, 0));
    
    vec4 sampled = texture2D(Texture, uv);
    
    vec4 sampled_left = texture2D(Texture, uv - vec2(1.0/screen.x, 0.0));
    vec4 sampled_left_2 = texture2D(Texture, uv - vec2(2.0/screen.x, 0.0));
    vec4 sampled_right = texture2D(Texture, uv + vec2(1.0/screen.x, 0.0));
    vec4 sampled_right_2 = texture2D(Texture, uv + vec2(2.0/screen.x, 0.0));
    vec4 sampled_up = texture2D(Texture, uv - vec2(0.0, 1.0/screen.y));
    vec4 sampled_up_2 = texture2D(Texture, uv - vec2(0.0, 2.0/screen.y));
    vec4 sampled_down = texture2D(Texture, uv + vec2(0.0, 1.0/screen.y));
    vec4 sampled_down_2 = texture2D(Texture, uv + vec2(0.0, 2.0/screen.y));
    
    vec4 sampled_up_left = texture2D(Texture, uv - 1.0/screen);
    vec4 sampled_up_right = texture2D(Texture, uv + vec2(1.0/screen.x, -1.0/screen.y));
    vec4 sampled_down_left = texture2D(Texture, uv + vec2(-1.0/screen.x, 1.0/screen.y));
    vec4 sampled_down_right = texture2D(Texture, uv + 1.0/screen);

    float double_length = 1.0; // active
//    float double_length = 0.0;
    float adjacent_4 = 
        sampled_left.a
        + sampled_right.a
        + sampled_up.a
        + sampled_down.a
    ;
    float corners = 
        sampled_up_left.a
        + sampled_up_right.a
        + sampled_down_left.a
        + sampled_down_right.a
    ;
    float adjacent_long =
        sampled_left_2.a
        + sampled_right_2.a
        + sampled_up_2.a
        + sampled_down_2.a
    ;
    float alpha_surrounding_weighted = adjacent_4 + corners * 0.7 + adjacent_long * 0.5 * double_length;
    float alpha_surrounding = adjacent_4 + corners + adjacent_long;
    float neighbours = 12.0;
    float neighbours_weighted = 6.8 + 2.0 * double_length;
    
    float outer_alpha = alpha_surrounding / neighbours;
    float cut = 0.6;
//    float cut = value;
    float multiplier = min(cut, 1.0 - cut);
    float line = 1.0 - abs(outer_alpha - cut) * (1.0 / multiplier);
    if (outer_alpha> cut) {
        gl_FragColor =  mix(color, outline_color, line);
    } else {
        gl_FragColor = vec4(outline_color.rgb, line);
    }
}

