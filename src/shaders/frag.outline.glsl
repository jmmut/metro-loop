#version 130
precision lowp float;

varying vec4 color;
varying vec2 uv;
varying vec3 pos;

uniform sampler2D Texture;
uniform vec4 outline_color;
//uniform vec2 texture_size;
//uniform vec2 texture_pos;
//uniform float value;

// apparently text is rendered only in the alpha channel, and both the letters and the background
// are white. This was unnecessarily hard to reverse engineer!

void main() {
    vec4 text_color = color;
//    vec2 correct_uv = (pos.xy - texture_pos) / texture_size;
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

//    float alpha_surrounding = 
//        sampled_left.a
//        + sampled_right.a
//        + sampled_up.a
//        + sampled_down.a
//        + sampled_left_2.a
//        + sampled_right_2.a
//        + sampled_up_2.a
//        + sampled_down_2.a
//        + sampled_up_left.a
//        + sampled_up_right.a
//        + sampled_down_left.a
//        + sampled_down_right.a
//    ;
    float double_length = 1.0; // active
//    float double_length = 0.0;
//    float alpha_surrounding_weighted = 
//        sampled_left.a * 1.0
//        + sampled_right.a  * 1.0
//        + sampled_up.a  * 1.0
//        + sampled_down.a  * 1.0
//        + sampled_left_2.a * 0.5 * double_length
//        + sampled_right_2.a  * 0.5 * double_length
//        + sampled_up_2.a  * 0.5 * double_length
//        + sampled_down_2.a  * 0.5 * double_length
//        + sampled_up_left.a * 0.7
//        + sampled_up_right.a * 0.7
//        + sampled_down_left.a  * 0.7
//        + sampled_down_right.a * 0.7
//    ;
    float adjacent_4 = 
        sampled_left.a * 1.0
        + sampled_right.a * 1.0
        + sampled_up.a * 1.0
        + sampled_down.a * 1.0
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
    
    
//    float outer_alpha = alpha_surrounding / neighbours;
////    float line = 1.0 - abs(outer_alpha - 0.5) * 2.0;
//    float line = outer_alpha;
////    line = line * line;
////    line = smoothstep(0.0, 1.0, line);
////    if (sampled.a > 0.5) {
////        gl_FragColor =  mix(fill_color, text_color, line);
//    if (sampled.a == 1.0) {
//        gl_FragColor = fill_color;
//    } else {
//        gl_FragColor = vec4(text_color.rgb, line);
//    }
//    
//    
//    
//    float close_neighbours = 8.0;
//    if (sampled.a == 1.0) {
////        if (corners + adjacent_4 < close_neighbours) {
//            float inner_alpha = 1.0 - (corners + adjacent_4) / close_neighbours;
//            gl_FragColor = mix(fill_color, text_color, inner_alpha);
////            gl_FragColor = vecfill_color;
////        }
//    } else if (sampled.a == 0.0) {
//        gl_FragColor = vec4(fill_color.rgb, 0.0);
//    } else {
//
//        gl_FragColor = vec4(text_color.rgb, sampled.a);
//    }
//    
//    if (sampled.a > 0.5) {
//        gl_FragColor = mix(text_color, fill_color, (sampled.a - 0.5) * 2.0);
//    } else {
//        float outer_alpha = alpha_surrounding / neighbours;
//        gl_FragColor = vec4(text_color.rgb, outer_alpha + 0.2); 
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), text_color, sampled.a * 2.0);
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), text_color, outer_alpha * 2.0);
////        vec3 mixed = mix(vec3(0.0, 0.0, 0.0), vec4(1.0, 0.0, 0.0), outer_alpha * 2.0);
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), vec4(1.0, 0.0, 0.0, 1.0), outer_alpha * 2.0);
//    }
//    if (uv.x < 0.1) {
//        gl_FragColor = vec4(1.0, 0.0, 0.0, 1.0);
//    }
    
//        gl_FragColor = vec4(text_color.rgb, outer_alpha); 
    
    
    
//    float close_neighbours = 8.0;
//    if (sampled.a == 1.0) {
////        float inner_alpha = (corners + adjacent_4) / close_neighbours;
////        gl_FragColor = mix(text_color, fill_color, inner_alpha);
//        float inner_alpha = alpha_surrounding_weighted / neighbours_weighted;
//        gl_FragColor = mix(text_color, fill_color, inner_alpha);
////        float inner_alpha = alpha_surrounding / neighbours;
////        gl_FragColor = mix(text_color, fill_color, inner_alpha);
//    } else {
//        float inner_alpha = alpha_surrounding / neighbours;
////        inner_alpha *= 1.2;
//        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), text_color, inner_alpha);
////        gl_FragColor = vec4(0.0, 0.0, 0.0, 0.0);
//    }
    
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

//    } else if (sampled.a > 0.5) {
//        gl_FragColor = mix(text_color, fill_color, (sampled.a - 0.5) * 2.0);
//    } else {
//        float outer_alpha = alpha_surrounding / neighbours;
//        gl_FragColor = vec4(text_color.rgb, outer_alpha ); 
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), text_color, sampled.a * 2.0);
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), text_color, outer_alpha * 2.0);
////        vec3 mixed = mix(vec3(0.0, 0.0, 0.0), vec4(1.0, 0.0, 0.0), outer_alpha * 2.0);
////        gl_FragColor = mix(vec4(0.0, 0.0, 0.0, 0.0), vec4(1.0, 0.0, 0.0, 1.0), outer_alpha * 2.0);
//    }



//    gl_FragColor = color;
//    gl_FragColor = vec4(sampled.rgb, 1.0);
    
//    if (sampled.a > 0.0) {
//        gl_FragColor = vec4(1.0, 1.0, 1.0, 1.0) * sampled.a;
//    } else {
//        gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);
//    }
}

