use crate::render::draw_triangles;
use crate::scenes::help::empty_rect;
use crate::scenes::main_menu::options_button::{
    Options, get_options_size, pinpoint_animation_stage, render,
};
use crate::scenes::play::{new_text_pad, reset_render_target};
use crate::shaders::{ASPECT_NAME, POSITION_NAME};
use crate::theme::{Theme, render_text};
use crate::{
    AnyError, BACKGROUND, FAILING, HOVERED_CELL, NextStage, STATIC_RAIL, STYLE, SUCCESS,
    TRANSPARENT, USER_FIX_MARKER, color_average_weight, new_layout,
};
use juquad::SizeInPixels2d;
use juquad::draw::{draw_rect, draw_rect_lines, to_rect};
use juquad::input::input_macroquad::InputMacroquad;
use juquad::input::input_trait::InputTrait;
use juquad::interpolation::{Interpolation, smoother};
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::{StateStyle, Style, interact};
use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::WHITE;
use macroquad::input::{KeyCode, is_key_pressed};
use macroquad::material::{gl_use_default_material, gl_use_material};
use macroquad::miniquad::date::now;
use macroquad::prelude::{
    Color, DrawTextureParams, Image, Rect, RenderTarget, TextParams, Texture2D, Vec2,
    clear_background, draw_text_ex, draw_texture, draw_texture_ex, next_frame, screen_height,
    screen_width, vec2,
};

pub const MAIN_MENU_CAMPAIGN_STYLE: Style = get_main_menu_style(SUCCESS);
pub const MAIN_MENU_OPTIONS_STYLE: Style = get_main_menu_style(USER_FIX_MARKER);
pub const MAIN_MENU_EXIT_STYLE: Style = get_main_menu_style(FAILING);

const EXIT_SPEED: f32 = 0.2;

const fn get_main_menu_style(color: Color) -> Style {
    let mut style = STYLE;
    style.hovered.text_color = BACKGROUND;
    style.hovered.bg_color = color;
    style.hovered.border_color = color;
    style.pressed.text_color = BACKGROUND;
    style.pressed.bg_color = color;
    style.pressed.border_color = color;
    style.at_rest.text_color = STATIC_RAIL;
    style.at_rest.bg_color = HOVERED_CELL;
    style.at_rest.border_color = STATIC_RAIL;
    style
}

pub struct Buttons {
    campaign: Button,
    options: Button,
    quit: Button,
}
impl Buttons {
    pub fn list(&self) -> Vec<&Button> {
        vec![&self.campaign, &self.options, &self.quit]
    }
}
impl From<[Button; 3]> for Buttons {
    fn from(value: [Button; 3]) -> Self {
        let [campaign, options, quit] = value;
        Self {
            campaign,
            options,
            quit,
        }
    }
}

pub async fn main_menu(theme: &mut Theme) -> Result<NextStage, AnyError> {
    let input: Box<dyn InputTrait> = Box::new(InputMacroquad);
    let mut previous_screen = Vec2::default();
    let mut options = Options::new();
    let mut previous_time = now();

    let mut campaign_image = Image::gen_image_color(1, 1, BACKGROUND);
    let mut sample = 0.5_f64;
    let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;

    let mut exit_elapsed = 0.0;
    loop {
        let current_time = now();
        let delta_time = current_time - previous_time;
        let screen = vec2(screen_width(), screen_height());
        theme.layout = new_layout(screen.x, screen.y);

        let button_margin = theme.button_margin() * 0.5;
        let button_margin_v = vec2(button_margin, button_margin);

        let panel_size = Vec2::splat(screen.x.min(screen.y)) - 2.0 * button_margin;
        let panel_pos = vec2(screen.x * 0.5 - panel_size.x * 0.5, button_margin);
        let panel = to_rect(panel_pos, panel_size);

        let (options_rect, campaign_rect, exit_rect) = compute_layout(button_margin, panel);

        if screen != previous_screen {
            options.reset(panel_size, theme);
            campaign_image = Image::gen_image_color((campaign_rect.w) as u16, 1, WHITE);
        }
        previous_screen = screen;
        options.update(delta_time, panel_size, theme);
        clear_background(BACKGROUND);
        // draw_rect(panel, DARKGRAY);

        ////////////////////// options
        let interaction = interact(options_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Options);
        }
        render(
            options_rect,
            interaction,
            button_margin,
            &theme,
            &mut options.julia_texture,
            &mut options.animate,
        );

        ////////////////// campaign
        let interaction = interact(campaign_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::LevelSelector);
        }
        if interaction.is_hovered() && theme.preferences.texture_animations {
            let pixels = campaign_image.get_image_data_mut();
            for pixel in pixels {
                pixel[0] = pixel[0].max(1) - 1;
                pixel[1] = pixel[1].max(1) - 1;
                pixel[2] = pixel[2].max(1) - 1;
            }
            let pixel_x =
                (campaign_image.width as f32 * sample as f32) as u32 % campaign_image.width as u32;
            campaign_image.set_pixel(pixel_x, 0, WHITE);
            sample = (sample + phi).fract();
        }
        let state_style = MAIN_MENU_CAMPAIGN_STYLE.choose(interaction);
        if theme.preferences.texture_animations {
            draw_texture_ex(
                &Texture2D::from_image(&campaign_image),
                campaign_rect.x,
                campaign_rect.y,
                state_style.bg_color,
                DrawTextureParams {
                    dest_size: Some(campaign_rect.size()),
                    ..DrawTextureParams::default()
                },
            );
        } else {
            draw_rect(campaign_rect, state_style.bg_color);
        }
        draw_rect_lines(campaign_rect, 2.0, state_style.border_color);
        let anchor = Anchor::from_top(campaign_rect, Horizontal::Left, button_margin_v);
        let pad = vec2(0.0, 0.5);
        let mut campaign_text = new_text_pad(
            "CAMPAIGN",
            anchor,
            2.0 * theme.font_size(),
            Some(&theme.resources.title_font),
            pad,
            mq_measure_text,
        );
        let text_height_repetition = campaign_text.rect().h - theme.font_size() * 0.75;
        let times = ((campaign_rect.h - button_margin) / text_height_repetition).floor() as i32;
        let mut color = state_style.text_color;
        for i in 0..times {
            render_text(
                &campaign_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: color,
                    border_color: TRANSPARENT,
                },
            );
            if i == 0 {
                color.a = 0.5;
            }
            color.a *= 0.7;
            campaign_text.rect.y += text_height_repetition;
        }

        ////////////////////// exit
        let interaction = interact(exit_rect, &input);
        if interaction.is_clicked() {
            return Ok(NextStage::Quit);
        }
        if interaction.is_hovered() && theme.preferences.texture_animations {
            exit_elapsed += delta_time;
        }
        let state_style = MAIN_MENU_EXIT_STYLE.choose(interaction);
        draw_rect(exit_rect, state_style.bg_color);

        let pad = Vec2::splat(theme.font_size() * 0.5);
        let triangles_color =
            color_average_weight(state_style.text_color, state_style.bg_color, 0.5);
        let envelope_pad = vec2(1.0, 1.0);
        let (_side, small_side) = envelope_sides(theme);
        let corner = vec2(
            exit_rect.right(), /*- envelope_pad.x - side*/
            exit_rect.bottom() - envelope_pad.y - small_side,
        );
        let anchor = Anchor::leftwards_v(empty_rect(corner), Vertical::Bottom, pad);
        // let mut exit_text = new_text_internal(
        //     "EXIT",
        //     anchor,
        //     1.5,
        //     &theme.layout,
        //     Some(&theme.resources.title_font),
        // );
        let mut exit_text = new_text_pad(
            "EXIT",
            anchor,
            1.5 * theme.font_size(),
            Some(&theme.resources.title_font),
            Vec2::default(),
            mq_measure_text,
        );
        draw_upper_envelope(
            exit_rect,
            triangles_color,
            envelope_pad,
            exit_text.size(),
            theme,
        );
        // higher speed in bigger panels to keep speed perception
        let pixels_per_frame = EXIT_SPEED * exit_rect.w;
        let offset = exit_elapsed as f32 * pixels_per_frame;
        let exits_margin = theme.font_size();
        let offset_reduction = exit_text.rect().w + exits_margin;
        exit_text.rect.x += -offset - exit_text.rect.w + exits_margin * 0.2;
        if exit_text.rect.right() < exit_rect.x {
            exit_text.rect.x += offset_reduction;
            exit_elapsed -= (offset_reduction / pixels_per_frame) as f64;
        }
        while exit_text.rect().right() <= exit_rect.right() {
            render_text(
                &exit_text,
                &StateStyle {
                    bg_color: TRANSPARENT,
                    text_color: state_style.text_color,
                    border_color: TRANSPARENT,
                },
            );
            // draw_rect_lines(exit_text.rect(), 2.0, macroquad::color::RED);
            exit_text.rect.x += offset_reduction;
        }
        if theme.preferences.texture_animations {
            let anchor = Anchor::top_right(exit_rect.right(), exit_text.rect().y);
            let rect = anchor.get_rect(exit_text.rect().size());
            draw_rect(rect, state_style.bg_color);
            // draw_rect_lines(rect, 2.0, WHITE);
            let anchor = Anchor::top_right(exit_rect.left(), exit_text.rect().y);
            draw_rect(
                anchor.get_rect(exit_text.rect().size() + vec2(exits_margin, 0.0)),
                BACKGROUND,
            );
            // draw_rect_lines(
            //     anchor.get_rect(exit_text.rect().size() + vec2(exits_margin, 0.0)),
            //     2.0,
            //     WHITE,
            // );
            let _corner = draw_lower_envelope(
                exit_rect,
                triangles_color,
                envelope_pad,
                exit_text.size(),
                theme,
            );
        }

        draw_rect_lines(exit_rect, 2.0, state_style.border_color);

        if is_key_pressed(KeyCode::P) {
            let (start, end, f) =
                pinpoint_animation_stage(&options.julia_positions, options.animation_duration);
            println!(
                "animation position {}, between {} and {}, at {}",
                options.animation, start, end, f
            );
        }
        if is_key_pressed(KeyCode::R) {
            return Ok(NextStage::MainMenu);
        }
        if is_key_pressed(KeyCode::Escape)
        // || buttons.quit.interact().is_clicked()
        {
            return Ok(NextStage::Quit);
        }
        //
        // for b in buttons.list() {
        //     render_button(b);
        // }
        previous_time = current_time;
        next_frame().await;
    }
}

fn compute_layout(button_margin: f32, panel: Rect) -> (Rect, Rect, Rect) {
    let options_anchor = Anchor::from_right(panel, Vertical::Center, Vec2::default());
    let options_rect = options_anchor.get_rect(get_options_size(panel.size()));

    let campaign_anchor = Anchor::from_top(panel, Horizontal::Left, Vec2::default());
    let campaign_rect = campaign_anchor.get_rect(vec2(
        panel.size().x - options_rect.w - button_margin,
        panel.size().y * 0.8,
    ));

    let exit_anchor = Anchor::below(campaign_rect, Horizontal::Left, button_margin);
    let exit_rect = exit_anchor.get_rect(vec2(
        campaign_rect.w,
        panel.size().y - button_margin - campaign_rect.h,
    ));
    (options_rect, campaign_rect, exit_rect)
}

// returns the point where content can do Anchor::bottom_right(p).
fn draw_upper_envelope(
    exit_rect: Rect,
    color: Color,
    pad: Vec2,
    coverage_size: Vec2,
    theme: &Theme,
) {
    let (side, small_side) = envelope_sides(theme);
    let should_draw = theme.preferences.texture_animations;
    if should_draw {
        let content_size = exit_rect.size() - 2.0 * pad;
        let anchor_top = Anchor::from_right(exit_rect, Vertical::Top, pad);
        let anchor = Anchor::chain(
            Horizontal::Right,
            Vertical::Top,
            anchor_top,
            vec2(coverage_size.x - pad.x, 0.0) * 0.5,
        );
        let rect = anchor.get_rect(vec2(
            (coverage_size.x * 1.5).min(content_size.x - coverage_size.x),
            small_side,
        ));
        // draw_rect(rect, color);
        let vertices = [
            vec2(rect.right() /*- rect.h *2.0*/, rect.top()),
            vec2(rect.left(), rect.top()),
            vec2(rect.right() - rect.h, rect.bottom()),
            vec2(rect.left(), rect.bottom()),
        ];
        draw_triangles(&vertices, color);
        let triangle_size = vec2(side * 2.0, side * 1.0);
        let triangle_start = rect.left() + small_side;
        let times = ((triangle_start - exit_rect.x - pad.x) / triangle_size.x).floor() as i32;
        let mut anchor = Anchor::top_right(triangle_start, exit_rect.y + pad.y);
        for i in 0..times {
            {
                let is_last_one = i == times - 1;
                let rect = anchor.get_rect(triangle_size);
                let rect = if is_last_one {
                    rect.combine_with(empty_rect(exit_rect.point() + pad))
                } else {
                    rect
                };
                let first = vec2(rect.right(), rect.top());
                let second = if is_last_one {
                    rect.point()
                } else {
                    vec2(rect.center().x, rect.top())
                };
                let third = vec2(rect.right() - side, rect.bottom());
                let forth = vec2(rect.left(), rect.bottom());
                let vertices = [first, second, third, forth];
                draw_triangles(&vertices, color);
                anchor = Anchor::top_right_v(rect.point());
            }

            // {
            //     let rect = anchor_bottom.get_rect(triangle_size);
            //     let first = vec2(rect.right(), rect.top());
            //     let second = vec2(rect.center().x, rect.top());
            //     let third = vec2(rect.center().x, rect.bottom());
            //     let forth = vec2(rect.left(), rect.bottom());
            //     let vertices = [first, second, third, forth];
            //     draw_triangles(&vertices, color);
            //     anchor_bottom = Anchor::top_right_v(rect.point());
            // }

            // {
            //     let rect = anchor_bottom.get_rect(triangle_size);
            //     let first = vec2(rect.right(), rect.bottom());
            //     let second = vec2(rect.center().x, rect.bottom());
            //     let third = vec2(rect.center().x, rect.top());
            //     let forth = vec2(rect.left(), rect.top());
            //     let vertices = [first, second, third, forth];
            //     draw_triangles(&vertices, triangles_color);
            //     anchor_bottom = Anchor::top_right_v(forth);
            // }
        }
    }
}
fn draw_lower_envelope(
    exit_rect: Rect,
    color: Color,
    pad: Vec2,
    coverage_size: Vec2,
    theme: &Theme,
) {
    let should_draw = theme.preferences.texture_animations;
    if should_draw {
        let content_size = exit_rect.size() - pad; // should be 2*pad, but I get 1 pixels gaps
        let anchor_top = Anchor::from_right(exit_rect, Vertical::Top, pad);
        let ref_point = vec2(
            exit_rect.right() - coverage_size.x,
            exit_rect.bottom() - pad.y,
        )
        .round();
        let (_side, small_side) = envelope_sides(theme);
        // let center_to_ref = ref_point.x - exit_rect.center().x;
        // if center_to_ref > 0.0 {
        let size = vec2(small_side, small_side);
        let rect = Anchor::bottom_right_v(ref_point).get_rect(size);
        draw_rect(rect, color);
        // let vertices = [
        //     vec2(rect.right(), rect.top()),
        //     vec2(rect.left() - rect.h, rect.top()),
        //     vec2(rect.right(), rect.bottom()),
        //     vec2(rect.left(), rect.bottom()),
        // ];
        // draw_triangles(&vertices, color);
        let size = vec2(small_side * 5.0, small_side);
        let rect = Anchor::from_left(exit_rect, Vertical::Bottom, vec2(0.0, 0.0)).get_rect(size);
        let vertices = [
            vec2(rect.right(), rect.top()),
            vec2(rect.left() + rect.h, rect.top()),
            vec2(rect.right(), rect.bottom()),
            vec2(rect.left(), rect.bottom()),
        ];
        draw_triangles(&vertices, color);
        // }
        let central_rect =
            Anchor::bottom_left_v(ref_point).get_rect(vec2(small_side, content_size.y));
        // draw_rect(rect, color);
        let rect = central_rect;
        let vertices = [
            vec2(rect.right(), rect.top()),
            vec2(rect.left(), rect.top() + rect.w),
            vec2(rect.right(), rect.bottom() - rect.w),
            vec2(rect.left(), rect.bottom()),
        ];
        draw_triangles(&vertices, color);

        let corner_rect = anchor_top.get_rect(vec2(small_side, content_size.y * 0.5));
        let rect = corner_rect;
        // draw_rect(rect, color);
        let vertices = [
            vec2(rect.right(), rect.top() /* + rect.w*/),
            vec2(rect.left(), rect.top()),
            vec2(rect.right(), rect.bottom() + rect.w),
            vec2(rect.left(), rect.bottom()),
        ];
        draw_triangles(&vertices, color);

        let rect = Anchor::top_left(central_rect.right(), central_rect.top())
            .get_rect(vec2(small_side, content_size.y * 0.5));
        // draw_rect(rect, color);
        let vertices = [
            vec2(rect.right(), rect.top()),
            vec2(rect.left(), rect.top()),
            vec2(rect.right(), (rect.bottom() - rect.w).max(rect.top())),
            vec2(rect.left(), rect.bottom()),
        ];
        draw_triangles(&vertices, color);

        let rect = Anchor::rightwards(rect, Vertical::Top, 0.0)
            .get_rect(vec2(corner_rect.left() - rect.right(), small_side));
        draw_rect(rect, color);

        // let rect = Anchor::top_right_v(central_rect.point()).get_rect(vec2(small_side, small_side));
        // // draw_rect(rect, color);
        // let vertices = [
        //     vec2(rect.right(), rect.top()),
        //     vec2(rect.left(), rect.top()),
        //     vec2(rect.right(), rect.bottom()),
        // ];
        // draw_triangles(&vertices, color);
    }
    //
    // let anchor_top = Anchor::from_right(exit_rect, Vertical::Top, pad);
    // // let mut anchor_bottom = Anchor::from_right(exit_rect, Vertical::Bottom, pad);
    // let (side, small_side) = envelope_sides(theme);
    //
    // let rect = anchor_top.get_rect(vec2(side, exit_rect.h * 0.5));
    // // draw_rect(rect, color);
    // let slope_corner = vec2(rect.right(), rect.bottom() - side);
    // let vertices = [
    //     vec2(rect.right(), rect.top()),
    //     vec2(rect.left(), rect.top()),
    //     slope_corner,
    //     vec2(rect.left(), rect.bottom()),
    // ];
    // if should_draw {
    //     // draw_triangles(&vertices, color);
    // }
    //
    // let top_right = rect.point() + vec2(0.0, small_side);
    // let bottom_left = vec2(top_right.x - side, exit_rect.bottom() - pad.y);
    // let rect = empty_rect(top_right).combine_with(empty_rect(bottom_left));
    // // let rect = Anchor::top_right_v(rect.point() + vec2(0.0, small_side))
    // //     .get_rect(vec2(small_side, exit_rect.bottom() - pad.y));
    // let result = vec2(rect.left(), rect.bottom() - side);
    // if should_draw {
    //     let vertices = [
    //         vec2(rect.right(), rect.top()),
    //         vec2(rect.left(), rect.top() + side),
    //         vec2(rect.right(), rect.bottom() - small_side),
    //         vec2(rect.left(), rect.bottom()),
    //     ];
    //     // draw_triangles(&vertices, color);
    //
    //     // draw_rect(
    //     //     Anchor::leftwards(rect, Vertical::Bottom, 0.0)
    //     //         .get_rect(vec2(exit_rect.w * 0.5, small_side)),
    //     //     color,
    //     // );
    // }
    // result
}

fn envelope_sides(theme: &Theme) -> (f32, f32) {
    let side = theme.font_size() * 1.5;
    let small_side = side * 0.5;
    (side, small_side)
}
