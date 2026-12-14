#version 130
precision lowp float;

varying vec4 color;
varying vec2 uv;
varying vec3 pos;

uniform sampler2D Texture;
//uniform vec4 text_color;
uniform vec4 fill_color;
uniform vec2 texture_size;
uniform vec2 texture_pos;


// apparently text is rendered only in the alpha channel, and both the letters and the background
// are white. This was unnecessarily hard to reverse engineer!

void main() {
    vec4 text_color = color;
    vec2 correct_uv = (pos.xy - texture_pos) / texture_size;
//    gl_FragColor = vec4(correct_uv, 0.0, 1.0); // bump the opacity
//    return ;
//    vec2 uv = correct_uv;
//    vec2 screen = texture_size;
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

    float alpha_surrounding = 
        sampled_left.a
        + sampled_right.a 
        + sampled_up.a 
        + sampled_down.a 
        + sampled_left_2.a
        + sampled_right_2.a 
        + sampled_up_2.a 
        + sampled_down_2.a 
        + sampled_up_left.a 
        + sampled_up_right.a
        + sampled_down_left.a 
        + sampled_down_right.a;
    float neighbours = 12.0;
    
//    if (sampled.a == 0.0) {
//        if (alpha_surrounding > 0.0) {
//            float outer_alpha = alpha_surrounding / neighbours;
//            gl_FragColor = vec4(text_color.rgb, 0.0); 
//        } else {
//            gl_FragColor = vec4(text_color.rgb, 0.0);
//        }
//    } else if (sampled.a == 1.0) {
//        if (alpha_surrounding < neighbours) {
//            float inner_alpha = 1.0 - alpha_surrounding / neighbours;
//            gl_FragColor = mix(fill_color, text_color, inner_alpha);
//            gl_FragColor = fill_color;
//        } else {
//            gl_FragColor = fill_color;
//        }
//    } else {
//        // in the gradient border
////        gl_FragColor = vec4(sampled.rgb * sampled.a + outline_color.rgb * (1.0 - sampled.a), 1.0);
//        
//        float middle_alpha = alpha_surrounding / neighbours;
//        gl_FragColor = vec4(text_color.rgb, middle_alpha);
////        gl_FragColor = vec4(text_color.rgb, 1.0); // bump the opacity
//    }
//    
    
    
    float outer_alpha = alpha_surrounding / neighbours;
    float line = 1.0 - abs(outer_alpha - 0.5) * 2.0;
    if (sampled.a > 0.5) {
        gl_FragColor =  mix(fill_color, text_color, line);
    } else {
        gl_FragColor = vec4(text_color.rgb, line);
    }
    
//    gl_FragColor = color;
//    gl_FragColor = vec4(sampled.rgb, 1.0);
    
//    if (sampled.a > 0.0) {
//        gl_FragColor = vec4(1.0, 1.0, 1.0, 1.0) * sampled.a;
//    } else {
//        gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);
//    }
}

