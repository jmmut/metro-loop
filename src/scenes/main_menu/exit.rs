use crate::render::draw_triangles;
use crate::scenes::help::empty_rect;
use crate::scenes::main_menu::main_menu::MAIN_MENU_EXIT_STYLE;
use crate::scenes::play::new_text_pad;
use crate::theme::{Theme, render_text};
use crate::{BACKGROUND, TRANSPARENT, color_average_weight};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::input::input_trait::InputTrait;
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::anchor::{Anchor, Horizontal, Vertical};
use juquad::widgets::text::TextRect;
use juquad::widgets::{Interaction, StateStyle, Widget};
use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};

pub const EXIT_SPEED: f32 = 0.2;

pub fn interact(
    delta_time: f64,
    exit_rect: Rect,
    input: &Box<dyn InputTrait>,
    theme: &Theme,
    exit_elapsed: &mut f64,
) -> Interaction {
    let interaction = juquad::widgets::interact(exit_rect, input);
    if interaction.is_hovered() && theme.preferences.texture_animations {
        *exit_elapsed += delta_time;
    }
    interaction
}
pub fn render(interaction: Interaction, exit_rect: Rect, theme: &Theme, exit_elapsed: &mut f64) {
    let state_style = MAIN_MENU_EXIT_STYLE.choose(interaction);
    draw_rect(exit_rect, state_style.bg_color);

    let pad = Vec2::splat(theme.font_size() * 0.5);
    let triangles_color = color_average_weight(state_style.text_color, state_style.bg_color, 0.5);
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

    let pixels_per_frame = EXIT_SPEED * exit_rect.w;
    let offset = *exit_elapsed as f32 * pixels_per_frame;
    let exits_margin = theme.font_size();
    let offset_reduction = exit_text.rect().w + exits_margin;
    exit_text.rect.x += -offset - exit_text.rect.w + exits_margin * 0.2;
    if exit_text.rect.right() < exit_rect.x {
        exit_text.rect.x += offset_reduction;
        *exit_elapsed -= (offset_reduction / pixels_per_frame) as f64;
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
