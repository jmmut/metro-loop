use crate::levels::Levels;
use crate::logic::grid::Grid;
use crate::scenes::loading_screen::{Resources, TEXT_FONT, TITLE_FONT, Textures};
use crate::shaders::{Materials, init_noop_material};
use crate::sound::Sounds;
use crate::{
    AnyResult, CELL_HEIGHT, CELL_PAD, CELL_WIDTH, DISABLED_STYLE, GRID_PAD, NUM_COLUMNS, NUM_ROWS,
    RAIL_WIDTH, STYLE,
};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::lazy::text::mq_measure_text;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal};
use juquad::widgets::button::Button;
use juquad::widgets::button_group::{ButtonGroup, Direction, LabelGroup};
use juquad::widgets::text::TextRect;
use juquad::widgets::{Interaction, StateStyle};
use macroquad::color::BLACK;
use macroquad::math::{Rect, Vec2, f32};
use macroquad::prelude::{
    Font, Image, Texture2D, load_ttf_font_from_bytes, screen_height, screen_width, vec2,
};

pub struct Theme {
    pub resources: Resources,
    pub layout: Layout,
    pub preferences: Preferences,
}

#[derive(Copy, Clone)]
pub struct Preferences {
    pub rows: i32,
    pub columns: i32,
    pub texture_animations: bool,
}

impl Preferences {
    pub fn new() -> Self {
        Self {
            rows: NUM_ROWS,
            columns: NUM_COLUMNS,
            texture_animations: true,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Layout {
    pub screen_width: f32,
    pub screen_height: f32,
    pub font_size: f32,
    pub cell_width: f32,
    pub cell_height: f32,
    pub grid_pad: f32,
    pub cell_pad: f32,
    pub rail_width: f32,
    pub default_rows: i32,
    pub default_columns: i32,
}

pub fn new_layout_v(screen: Vec2) -> Layout {
    new_layout(screen.x, screen.y)
}

pub fn new_layout(screen_width: f32, screen_height: f32) -> Layout {
    const FONT_SIZE: f32 = 16.0;

    let update_scale = |value: f32| crate::choose_scale(screen_width, screen_height, value);
    let font_size = update_scale(FONT_SIZE).round();
    let grid_pad = update_scale(GRID_PAD).round();
    let cell_pad = update_scale(CELL_PAD).round();
    let rail_width = update_scale(RAIL_WIDTH).round();

    Layout {
        screen_width,
        screen_height,
        font_size,
        cell_width: CELL_WIDTH,
        cell_height: CELL_HEIGHT,
        grid_pad,
        cell_pad,
        rail_width,
        default_rows: NUM_ROWS,
        default_columns: NUM_COLUMNS,
    }
    .readjust()
}

impl Layout {
    pub fn readjust(self) -> Self {
        let screen_height_proportional = self.screen_width * 9.0 / 16.0;
        let screen_height = screen_height_proportional.min(self.screen_height);
        let screen_width = screen_height * 16.0 / 9.0;

        let cell_height = (screen_height - self.grid_pad * 2.0 + self.cell_pad)
            / self.default_rows as f32
            - self.cell_pad;
        let cell_width = cell_height;
        Self {
            screen_width,
            screen_height,
            font_size: self.font_size,
            cell_width,
            cell_height,
            grid_pad: self.grid_pad,
            cell_pad: self.cell_pad,
            rail_width: self.rail_width,
            default_rows: self.default_rows,
            default_columns: self.default_columns,
        }
    }
    pub fn resize_grid(mut self, new_rows: i32, new_columns: i32) -> Self {
        self.resize_grid_mut(new_rows, new_columns);
        self
    }
    /// for some reason, `a = A {..a}` works, but if we put that inside a function
    /// `fn recreate(self) -> A { A {..self} }`, then `a = a.recreate()` doesn't work.
    /// That's why we need this second function that takes mut refs.
    pub fn resize_grid_mut(&mut self, new_rows: i32, new_columns: i32) {
        *self = Layout {
            default_rows: new_rows,
            default_columns: new_columns,
            ..*self
        }
        .readjust()
    }
    pub fn grid_pad(&self) -> f32 {
        self.grid_pad
    }
    pub fn font_size(&self) -> f32 {
        self.font_size
    }
    pub fn cell_pad(&self) -> f32 {
        self.cell_pad
    }
}
impl Theme {
    pub fn useable_screen_size(&self) -> (f32, f32) {
        (self.layout.screen_width, self.layout.screen_height)
    }
    pub fn font_size(&self) -> f32 {
        self.layout.font_size
    }
    pub fn font_size_mut(&mut self) -> &mut f32 {
        &mut self.layout.font_size
    }
    pub fn cell_width(&self) -> f32 {
        self.layout.cell_width
    }
    pub fn cell_height(&self) -> f32 {
        self.layout.cell_height
    }
    pub fn cell_size(&self) -> Vec2 {
        vec2(self.cell_width(), self.cell_height())
    }
    pub fn grid_pad(&self) -> f32 {
        self.layout.grid_pad
    }
    pub fn grid_pad_intersection(&self) -> f32 {
        self.layout.grid_pad + self.cell_pad() * 0.5
    }
    pub fn cell_pad(&self) -> f32 {
        self.layout.cell_pad
    }
    pub fn ui_pad(&self) -> f32 {
        self.layout.cell_pad
    }
    pub fn rail_width(&self) -> f32 {
        self.layout.rail_width
    }
    pub fn rail_gap(&self) -> f32 {
        (self.cell_pad() - self.rail_width()) * 0.5
    }
    pub fn default_rows(&self) -> i32 {
        self.layout.default_rows
    }
    pub fn default_columns(&self) -> i32 {
        self.layout.default_columns
    }
    pub fn grid_width(&self, grid: &Grid) -> f32 {
        (self.cell_width() + self.cell_pad()) * grid.columns() as f32 - self.cell_pad()
    }
    pub fn default_width(&self) -> f32 {
        (self.cell_width() + self.cell_pad()) * self.default_columns() as f32 - self.cell_pad()
    }

    pub fn grid_height(&self, grid: &Grid) -> f32 {
        (self.cell_height() + self.cell_pad()) * grid.rows() as f32 - self.cell_pad()
    }
    pub fn default_height(&self) -> f32 {
        (self.cell_height() + self.cell_pad()) * self.default_rows() as f32 - self.cell_pad()
    }

    pub fn button_panel_width(&self, grid: &Grid) -> f32 {
        let (sw, _sh) = self.useable_screen_size();
        sw - self.grid_pad() * 3.0 - self.grid_width(grid)
    }
    pub fn default_button_panel_width(&self) -> f32 {
        let (sw, _sh) = self.useable_screen_size();
        sw - self.grid_pad() * 3.0 - self.default_width()
    }
    pub fn button_margin(&self) -> f32 {
        self.grid_pad() * 0.5
    }
    pub fn small_margin(&self) -> f32 {
        self.rail_width()
    }
    pub fn big_margin(&self) -> f32 {
        self.grid_pad()
    }
    pub fn menu_button_margin(&self) -> f32 {
        self.cell_pad()
    }
    pub fn button_panel_rect(&self, grid: &Grid) -> Rect {
        Rect::new(
            self.grid_width(grid) + self.grid_pad() * 2.0,
            self.grid_pad(),
            self.button_panel_width(grid),
            self.grid_height(grid),
        )
    }
    pub fn default_button_panel_rect(&self) -> Rect {
        Rect::new(
            self.default_width() + self.grid_pad() * 2.0,
            self.grid_pad(),
            self.default_button_panel_width(),
            self.default_height(),
        )
    }
    pub fn preferred_rows(&self) -> i32 {
        self.preferences.rows
    }
    pub fn preferred_rows_mut(&mut self) -> &mut i32 {
        &mut self.preferences.rows
    }
    pub fn preferred_columns(&self) -> i32 {
        self.preferences.columns
    }
    pub fn preferred_columns_mut(&mut self) -> &mut i32 {
        &mut self.preferences.columns
    }
    pub fn volume(&self) -> f32 {
        self.resources.sounds.volume
    }
    pub fn set_volume(&mut self, volume: f32) {
        self.resources.sounds.set_volume(volume)
    }

    pub fn new_button(&self, text: &str, anchor: Anchor) -> Button {
        new_button(text, anchor, self)
    }
    pub fn new_button_from_tr(&self, text_rect: TextRect) -> Button {
        text_rect.into()
    }
    pub fn new_text(&self, text: &str, anchor: Anchor) -> TextRect {
        self.new_text_size(text, anchor, 1.0)
    }
    pub fn new_text_size(&self, text: &str, anchor: Anchor, size_coef: f32) -> TextRect {
        new_text(text, anchor, size_coef, self)
    }

    pub fn small_triangle_half_width(&self) -> f32 {
        0.15
    }
    pub fn triangle_half_width(&self) -> f32 {
        0.3
    }
}

pub fn new_button(text: &str, anchor: Anchor, theme: &Theme) -> Button {
    let text_rect = new_text(text, anchor, 1.0, theme);
    text_rect.into()
}
pub fn new_button_min_size(text: &str, anchor: Anchor, theme: &Theme, width: f32) -> Button {
    let font = Some(theme.resources.button_font());
    let font_size = theme.font_size();
    let reference_size = mq_measure_text("Odp", font, font_size as u16, 1.0);
    let reference_height = reference_size.height;
    let text_dimensions = mq_measure_text(text, font, font_size as u16, 1.0);
    let pad = Vec2::new(
        ((width - text_dimensions.width) * 0.5).max(reference_height),
        reference_height * 0.75,
    );
    let size = Vec2::new(
        (text_dimensions.width + pad.x * 2.0).round(),
        (reference_height + pad.y * 2.0).round(),
    );
    let top_left = anchor.get_top_left_pixel(size);

    let rect = Rect::new(top_left.x, top_left.y, size.x, size.y);
    let text_rect = TextRect {
        text: text.to_string(),
        rect,
        font_size,
        font: Some(theme.resources.button_font().clone()),
        pad,
        offset_y: text_dimensions.offset_y,
        text_width: text_dimensions.width,
        text_height: text_dimensions.height,
        reference_height,
        reference_offset_y: reference_size.offset_y,
    };
    text_rect.into()
}
pub fn new_imm_button(text: &str, anchor: Anchor, theme: &Theme) -> (Rect, Interaction) {
    let mut button = new_button(text, anchor, theme);
    let interaction = button.interact();
    render_button(&button);
    (button.rect(), interaction)
}

pub fn labels_from_theme(theme: &Theme) -> LabelGroup {
    LabelGroup {
        font_size: 1.0,
        font: Some(theme.resources.text_font().clone()),
        alignment: Horizontal::Center,
        direction: Direction::Bottom,
        anchor: Default::default(),
        pad_x: None,
        pad_y: None,
        margin: 0.0,
    }
}
pub fn new_button_group(anchor: Anchor, theme: &Theme) -> ButtonGroup {
    new_button_group_generic(
        theme,
        LabelGroup {
            anchor,
            ..labels_from_theme(theme)
        },
    )
}
pub fn new_button_group_size(anchor: Anchor, theme: &Theme, font_size_coef: f32) -> ButtonGroup {
    new_button_group_generic(
        theme,
        LabelGroup {
            anchor,
            font_size: font_size_coef,
            ..labels_from_theme(theme)
        },
    )
}
pub fn new_button_group_direction(
    anchor: Anchor,
    theme: &Theme,
    direction: Direction,
) -> ButtonGroup {
    new_button_group_generic(
        theme,
        LabelGroup {
            anchor,
            direction,
            ..labels_from_theme(theme)
        },
    )
}
pub fn new_button_group_generic(theme: &Theme, labels: LabelGroup) -> ButtonGroup {
    let labels = LabelGroup {
        font_size: labels.font_size * theme.font_size(),
        ..labels
    };
    ButtonGroup::new_with_labels(labels)
}

pub fn render_button(button: &Button) {
    button.render_default(&STYLE);
}
pub fn render_disablable_button(button: &Button, disabled: bool) {
    if disabled {
        button.render(&DISABLED_STYLE, juquad::widgets::button::render_button);
    } else {
        button.render_default(&STYLE);
    }
}

pub fn new_text(text: &str, anchor: Anchor, size_coef: f32, theme: &Theme) -> TextRect {
    new_text_internal(
        text,
        anchor,
        size_coef,
        &theme.layout,
        Some(&theme.resources.text_font()),
    )
}
pub fn new_text_unloaded(text: &str, anchor: Anchor, size_coef: f32, layout: &Layout) -> TextRect {
    new_text_internal(text, anchor, size_coef, layout, None)
}
pub fn new_text_internal(
    text: &str,
    anchor: Anchor,
    size_coef: f32,
    layout: &Layout,
    font: Option<&Font>,
) -> TextRect {
    TextRect::new_generic(
        text,
        anchor,
        layout.font_size() * size_coef,
        font,
        mq_measure_text,
    )
}
#[allow(unused)]
pub fn new_text_group(anchor: Anchor, theme: &Theme) -> LabelGroup {
    LabelGroup::new_with_font(
        theme.font_size(),
        Some(theme.resources.text_font().clone()),
        anchor,
    )
}
pub fn new_text_group_generic(anchor: Anchor, theme: &Theme, labels: LabelGroup) -> LabelGroup {
    LabelGroup {
        anchor,
        font_size: labels.font_size * theme.font_size(),
        ..labels
    }
}
pub fn render_text(text_rect: &TextRect, style: &StateStyle) {
    draw_rect(text_rect.rect(), style.bg_color);
    text_rect.render_default(style)
}
pub fn render_tooltip(text_rect: &TextRect, style: &StateStyle) {
    draw_rect(text_rect.rect(), style.bg_color);
    draw_rect_lines(text_rect.rect(), 2.0, style.border_color);
    text_rect.render_default(style)
}

pub fn basic_theme() -> AnyResult<Theme> {
    let text_font_bytes = TITLE_FONT;
    let title_font_bytes = TEXT_FONT;
    let text_font = load_ttf_font_from_bytes(text_font_bytes)?;
    let title_font = load_ttf_font_from_bytes(title_font_bytes)?;
    let (sw, sh) = (screen_width(), screen_height());
    let layout = new_layout(sw, sh);
    let preferences = Preferences::new();
    let levels = Levels {
        sections: Vec::new(),
    };
    let sounds = Sounds::new_disabled();

    let noop_material = init_noop_material();
    let shaders = Materials {
        bands: noop_material.clone(),
        julia: noop_material.clone(),
        outline: noop_material.clone(),
        trama: noop_material.clone(),
        dithering: noop_material.clone(),
    };
    let textures = Textures {
        proserpina: Texture2D::from_image(&Image::gen_image_color(1, 1, BLACK)),
    };
    let resources = Resources {
        sounds,
        text_font,
        title_font,
        levels,
        shaders,
        textures,
    };
    let theme = Theme {
        resources,
        layout,
        preferences,
    };
    Ok(theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::new_layout;
    use crate::{DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH};

    #[ignore] // no need to continually test the layout, only when doing layout refactoring
    #[test]
    fn test_basic_layout() {
        let layout = new_layout(DEFAULT_WINDOW_WIDTH as f32, DEFAULT_WINDOW_HEIGHT as f32);
        assert_eq!(
            layout,
            Layout {
                screen_width: 988.44446,
                screen_height: 556.0,
                font_size: 16.0,
                cell_width: 37.9,
                cell_height: 37.9,
                grid_pad: 30.0,
                cell_pad: 13.0,
                rail_width: 5.0,
                default_rows: 10,
                default_columns: 11
            }
        );
    }
    #[ignore] // no need to continually test the layout, only when doing layout refactoring
    #[test]
    fn test_resize_grid() {
        let new_rows = 8;
        let new_columns = 9;
        let layout = new_layout(DEFAULT_WINDOW_WIDTH as f32, DEFAULT_WINDOW_HEIGHT as f32)
            .resize_grid(new_rows, new_columns);

        assert_eq!(
            layout,
            Layout {
                screen_width: 988.44446,
                screen_height: 556.0,
                font_size: 16.0,
                cell_width: 50.625,
                cell_height: 50.625,
                grid_pad: 30.0,
                cell_pad: 13.0,
                rail_width: 5.0,
                default_rows: 8,
                default_columns: 9
            }
        );
    }
    #[ignore] // no need to continually test the layout, only when doing layout refactoring
    #[test]
    fn test_resize_screen() {
        let layout = new_layout(DEFAULT_WINDOW_WIDTH as f32, DEFAULT_WINDOW_HEIGHT as f32);
        let sw = DEFAULT_WINDOW_WIDTH as f32 * 2.0;
        let sh = DEFAULT_WINDOW_HEIGHT as f32 * 2.0;
        let layout = new_layout(sw, sh).resize_grid(layout.default_rows, layout.default_columns);

        assert_eq!(
            layout,
            Layout {
                screen_width: 1976.8889,
                screen_height: 1112.0,
                font_size: 24.0,
                cell_width: 84.65,
                cell_height: 84.65,
                grid_pad: 45.0,
                cell_pad: 19.5,
                rail_width: 7.5,
                default_rows: 10,
                default_columns: 11
            }
        );
    }
}
