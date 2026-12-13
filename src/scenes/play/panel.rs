use crate::level_history::GameTrack;
use crate::logic::constraints::{Constraint, Goal, Satisfaction, Wording, compute_satisfaction};
use crate::render::{
    Animation, draw_blockade, draw_line_thickness, draw_rail, draw_station, get_success_color,
    render_cross, render_tick,
};
use crate::scenes::level_selector::new_tooltip;
use crate::scenes::play::State;
use crate::theme::{
    Theme, labels_from_theme, new_button, new_button_group, new_button_min_size, new_text,
    new_text_group_generic, render_button, render_disablable_button, render_text, render_tooltip,
};
use crate::{
    BACKGROUND, ENABLED_CELL, PANEL_BACKGROUND, SEE_SOLUTION_DURING_GAME, TEXT_STYLE, TRIANGLE,
    TRIANGLE_BORDER,
};
use juquad::draw::{draw_rect, draw_rect_lines};
use juquad::lazy::add_contour;
use juquad::widgets::Widget;
use juquad::widgets::anchor::{Anchor, Horizontal, Sense, Vertical};
use juquad::widgets::button::Button;
use juquad::widgets::button_group::LabelGroup;
use juquad::widgets::text::TextRect;
use macroquad::input::mouse_position;
use macroquad::math::{Rect, Vec2, vec2};

pub struct Panel {
    pub rect: Rect,
    pub level_title: TextRect,
    level_subtitle: Tooltip,
    pub help: Button,
    pub restart_game: Button,
    pub next_game: Button,
    pub main_menu: Button,
    pub show_solution: Option<Button>,
    satisfaction: SatisfactionPanel,
    next_allowed: bool,
}

impl Panel {
    pub fn new(
        panel_rect: Rect,
        satisfaction: Satisfaction,
        theme: &Theme,
        game_track: &GameTrack,
        next_allowed: bool,
    ) -> Self {
        let button_margin_v = Vec2::splat(theme.button_margin());
        let _half_pad = vec2(theme.cell_pad() * 0.5, 0.0);

        let level_name = game_track.get_title();
        let anchor_name = Anchor::from_top(panel_rect, Horizontal::Center, button_margin_v);
        let level_title = new_text(&level_name, anchor_name, 1.0, theme);
        let level_subtitle = Tooltip::Hidden(game_track.get_subtitle());

        // let anchor = Anchor::leftwards(level_title.rect(), Vertical::Center, _half_pad.x);
        let anchor = Anchor::leftwards(level_title.rect(), Vertical::Center, theme.cell_pad());
        let help = new_button("HELP", anchor, theme);

        let anchor_below_title =
            Anchor::below(level_title.rect(), Horizontal::Center, theme.cell_pad());
        let satisfaction_panel = SatisfactionPanel::new(satisfaction, anchor_below_title, theme);

        let anchor = Anchor::rightwards(level_title.rect(), Vertical::Center, theme.cell_pad());
        let next_game = new_button("NEXT", anchor, &theme);

        let anchor = Anchor::from_bottom(panel_rect, Horizontal::Center, button_margin_v);
        let button_group = new_button_group(anchor, theme);
        let [show_solution, restart_game, main_menu] =
            button_group.create([show_solution_text(false, true), "RESTART", "CAMPAIGN"]);

        // let fit_rect = help
        //     .rect()
        //     .combine_with(next_game.rect())
        //     .combine_with(main_menu.rect())
        //     .combine_with(create_show_solution(restart_game.rect(), false, true, theme).rect());
        // let fit_padded_rect = add_contour(fit_rect, Vec2::splat(theme.button_margin()));
        let fit_padded_rect = panel_rect; // TODO: fit the panel, but move the grid to the center or to the right
        let mut s = Self {
            rect: fit_padded_rect,
            level_title,
            level_subtitle,
            help,
            restart_game,
            next_game,
            main_menu,
            show_solution: Some(show_solution),
            satisfaction: satisfaction_panel,
            next_allowed,
        };
        s.add_satisfaction(&satisfaction, theme, false);
        s
    }
    pub fn new_from(other: &Panel, theme: &Theme, state: &State, game_track: &GameTrack) -> Self {
        Panel::new(
            theme.button_panel_rect(state.in_progress()),
            compute_satisfaction(&game_track.in_progress, state.constraints()),
            theme,
            game_track,
            other.next_allowed,
        )
    }

    pub fn allow_next(&mut self) {
        self.next_allowed = true;
    }
    pub fn is_next_allowed(&self) -> bool {
        self.next_allowed
    }

    pub fn add_satisfaction(
        &mut self,
        satisfaction: &Satisfaction,
        theme: &Theme,
        show_solution: bool,
    ) {
        let anchor = Anchor::below(
            self.level_title.rect(),
            Horizontal::Center,
            theme.cell_pad(),
        );
        let satisfaction_panel = SatisfactionPanel::new(*satisfaction, anchor, theme);
        self.satisfaction = satisfaction_panel;
        self.update_show_solution(&theme, show_solution, satisfaction.success());
    }

    pub fn update_show_solution(&mut self, theme: &Theme, show_solution: bool, success: bool) {
        self.show_solution = if success || SEE_SOLUTION_DURING_GAME {
            let show =
                create_show_solution(self.restart_game.rect(), show_solution, success, &theme);
            Some(show)
        } else {
            None
        };
    }

    pub fn filled_rect(&self) -> Rect {
        let mut rect = self.rect;
        rect.h = self.level_title.rect().bottom() - rect.y;
        rect
    }

    pub fn interact(&mut self, theme: &Theme) {
        for b in self.buttons_mut() {
            b.interact();
        }

        let mouse_pos = Vec2::from(mouse_position());

        if self.level_title.rect().contains(mouse_pos) {
            let text_rect = new_tooltip(self.level_subtitle.text(), mouse_pos, theme);
            self.level_subtitle = Tooltip::Shown(text_rect);
        } else {
            self.level_subtitle.hide();
        }
        self.satisfaction.interact(theme);
    }
    pub fn render_static(&self, theme: &Theme) {
        draw_rect(self.rect, PANEL_BACKGROUND);
        render_text(&self.level_title, &TEXT_STYLE);
        self.satisfaction.render_static(theme);
    }
    pub fn render_interactive(&self) {
        for b in self.buttons() {
            render_button(b);
        }

        if self.next_allowed {
            render_button(&self.next_game);
        } else {
            render_disablable_button(&self.next_game, true);
        }
        self.satisfaction.render_interactive();
        if let Tooltip::Shown(text_rect) = &self.level_subtitle {
            render_tooltip(text_rect, &TEXT_STYLE);
        }
    }
    pub fn buttons(&self) -> Vec<&Button> {
        let mut buttons = vec![&self.main_menu, &self.restart_game, &self.help];
        if let Some(button) = self.show_solution.as_ref() {
            buttons.push(button)
        }
        buttons
    }
    pub fn buttons_mut(&mut self) -> Vec<&mut Button> {
        let mut buttons = vec![&mut self.main_menu, &mut self.restart_game, &mut self.help];
        if self.next_allowed {
            buttons.push(&mut self.next_game);
        }
        if let Some(button) = self.show_solution.as_mut() {
            buttons.push(button)
        }
        buttons
    }
    pub fn active_tooltips(&self) -> Vec<SatisfactionType> {
        let mut active_satisfaction = Vec::new();
        match &self.satisfaction {
            SatisfactionPanel::Solved { .. } => {}
            SatisfactionPanel::Unsolved {
                satisfaction_types,
                tooltips,
                ..
            } => {
                for i in 0..tooltips.len() {
                    match tooltips[i] {
                        Tooltip::Hidden(_) => {}
                        Tooltip::Shown(_) => {
                            active_satisfaction.push(satisfaction_types[i]);
                        }
                    }
                }
            }
        }
        active_satisfaction
    }
}

fn create_show_solution(
    restart_game_rect: Rect,
    show_solution: bool,
    satisfied: bool,
    theme: &Theme,
) -> Button {
    let anchor = Anchor::above(restart_game_rect, Horizontal::Center, 0.0);
    let show_text = show_solution_text(show_solution, satisfied);
    let show = new_button_min_size(show_text, anchor, &theme, restart_game_rect.w);
    show
}

pub fn show_solution_text(show_solution: bool, satisfied: bool) -> &'static str {
    if show_solution {
        "HIDE SOLUTION"
    } else if satisfied {
        "SHOW POSSIBLE SOLUTION"
    } else {
        "GIVE UP"
    }
}

pub fn split_tuple_cp<const N: usize, T: Copy, U: Copy>(array: [(T, U); N]) -> ([T; N], [U; N]) {
    let mut ts: [T; N] = [array[0].0; N];
    let mut us: [U; N] = [array[0].1; N];

    for (i, (t, u)) in array.into_iter().enumerate() {
        ts[i] = t;
        us[i] = u;
    }

    (ts, us)
}
pub fn split_tuple<const N: usize, T, U>(array: [(T, U); N]) -> ([T; N], [U; N]) {
    let mut opt_ts: [Option<T>; N] = [const { None }; N];
    let mut opt_us: [Option<U>; N] = [const { None }; N];

    for (i, (t, u)) in array.into_iter().enumerate() {
        opt_ts[i] = Some(t);
        opt_us[i] = Some(u);
    }
    let ts = opt_ts.map(|t| t.unwrap());
    let us = opt_us.map(|u| u.unwrap());

    (ts, us)
}

enum SatisfactionPanel {
    Solved {
        text: TextRect,
    },
    Unsolved {
        // satisfaction: Satisfaction,
        // previous_rect: Rect,
        texts: Vec<TextRect>,
        successes: Vec<bool>,
        tooltips: Vec<Tooltip>,
        satisfaction_types: Vec<SatisfactionType>,
    },
}

const DUMMY_STRING: String = String::new();
enum Tooltip {
    Hidden(String),
    Shown(TextRect),
}
impl Tooltip {
    pub fn text(&self) -> &str {
        match self {
            Tooltip::Hidden(t) => t,
            Tooltip::Shown(t) => &t.text,
        }
    }
    pub fn take_text(self) -> String {
        match self {
            Tooltip::Hidden(t) => t,
            Tooltip::Shown(t) => t.text,
        }
    }
    pub fn hide(&mut self) {
        match self {
            Tooltip::Hidden(_) => {}
            Tooltip::Shown(_) => {
                // I couldn't figure out avoiding a string clone without a dummy tmp variable.
                // maybe the swap is more expensive than the clone.
                let mut tmp = Tooltip::Hidden(DUMMY_STRING);
                std::mem::swap(&mut tmp, self);
                *self = Tooltip::Hidden(tmp.take_text());
            }
        }
    }
}

pub fn station_render() -> impl Fn(&Theme) {
    |_theme| {}
}

#[derive(Copy, Clone, PartialEq)]
pub enum SatisfactionType {
    Stations,
    Bridges,
    CellCount,
    Reachable,
}
impl SatisfactionType {
    pub fn get(&self, satisfaction: &Satisfaction) -> (Goal, Wording, &'static str) {
        match self {
            SatisfactionType::Stations => (satisfaction.stations, Wording::Incorrect, "directions"),
            SatisfactionType::Bridges => (satisfaction.bridges, Wording::Incorrect, "fences"),
            SatisfactionType::CellCount => (satisfaction.cell_count, Wording::Missing, "blocks"),
            SatisfactionType::Reachable => (satisfaction.reachable, Wording::Isolated, "paths"),
        }
    }
}
impl SatisfactionPanel {
    pub fn new(satisfaction: Satisfaction, anchor: Anchor, theme: &Theme) -> Self {
        if satisfaction.success() {
            let text = new_text(&"SOLVED!", anchor, 2.0, &theme);
            Self::Solved { text }
        } else {
            let goals = [
                SatisfactionType::Stations,
                SatisfactionType::Bridges,
                SatisfactionType::CellCount,
                SatisfactionType::Reachable,
            ];
            let texts_and_tooltips = goals.map(|satisfaction_type| {
                let (goal, wording, name) = satisfaction_type.get(&satisfaction);
                let text = goal.format(wording);
                let success = goal.success();
                let tooltip = Tooltip::Hidden(goal.format_tooltip(wording, name));
                ((satisfaction_type, text), (success, tooltip))
            });
            let (texts_satis, successes_tooltips) = split_tuple(texts_and_tooltips);
            let (satisfaction_types, texts) = split_tuple(texts_satis);
            let (successes, tooltips) = split_tuple(successes_tooltips);

            let anchor = Anchor::chain(
                Horizontal::Left,
                Vertical::Top,
                anchor,
                vec2(0.0, theme.button_margin()),
            );
            let labels = new_text_group_generic(
                anchor,
                theme,
                LabelGroup {
                    alignment: Horizontal::Left,
                    margin: theme.cell_pad(),
                    ..labels_from_theme(theme)
                },
            );
            let text_rects = labels.create(texts);

            Self::Unsolved {
                texts: text_rects
                    .into_iter()
                    .map(|mut t| {
                        t.rect.x += t.rect.h * 0.5;
                        t
                    })
                    .collect(),
                successes: successes.into(),
                tooltips: tooltips.into(),
                satisfaction_types: satisfaction_types.into(),
            }
        }
    }
    pub fn interact(&mut self, theme: &Theme) {
        match self {
            Self::Unsolved {
                texts, tooltips, ..
            } => {
                let mouse_pos = Vec2::from(mouse_position());
                for (i, text) in texts.iter().enumerate() {
                    let tick_or_cross_rect = get_tick_or_cross_rect(text);
                    if text.rect().contains(mouse_pos)
                        || tick_or_cross_rect.contains(mouse_pos)
                        || get_icon_rect(&tick_or_cross_rect).contains(mouse_pos)
                    {
                        let anchor = Anchor::bottom_right_v(mouse_pos);
                        let tooltip = new_text(tooltips[i].text(), anchor, 1.0, theme);
                        tooltips[i] = Tooltip::Shown(tooltip);
                    } else {
                        match &tooltips[i] {
                            Tooltip::Hidden(_) => {}
                            Tooltip::Shown(text_rect) => {
                                tooltips[i] = Tooltip::Hidden(text_rect.text.to_string());
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    pub fn render_static(&self, theme: &Theme) {
        match self {
            Self::Solved { text, .. } => render_text(&text, &TEXT_STYLE),
            Self::Unsolved {
                texts, successes, ..
            } => {
                let mut cross_tick_rects = Vec::new();
                for (i, text_rect) in texts.iter().enumerate() {
                    render_text(&text_rect, &TEXT_STYLE);
                    let icon_rect = get_tick_or_cross_rect(text_rect);
                    cross_tick_rects.push((icon_rect, successes[i]));
                    render_tick_or_cross(icon_rect, successes[i], theme);
                }
                assert_eq!(cross_tick_rects.len(), 4);
                let (station_rect, station_success) = cross_tick_rects[0];
                let (bridge_rect, bridge_success) = cross_tick_rects[1];
                let (enabled_rect, _enabled_success) = cross_tick_rects[2];
                let (isolated_rect, isolated_success) = cross_tick_rects[3];

                let icon_size = station_rect.size();
                let margin_x = vec2(icon_size.x * 0.375, 0.0);
                let anchor = Anchor::top_right_v(station_rect.point() - margin_x);
                let icon_rect = anchor.get_rect(icon_size);
                // let icon_rect = add_contour(icon_rect, Vec2::splat(theme.cell_pad()));
                let width = vec2(icon_rect.w, 0.0);
                let start = icon_rect.center() - width * 0.5;
                // draw_rail_color(start, start + width, theme, false, RAIL);
                draw_line_thickness(start, start + width, theme.cell_pad(), BACKGROUND);
                let (color, color_border) =
                    get_success_color(Constraint::Station(Sense::Forwards), station_success, true);
                draw_station(
                    theme,
                    station_success,
                    color,
                    color_border,
                    start,
                    width,
                    false,
                    false,
                );

                let (color, color_border) =
                    get_success_color(Constraint::Blockade, bridge_success, true);
                let icon_size = station_rect.size();
                let margin_x = vec2(icon_size.x * 0.375, 0.0);
                let anchor = Anchor::top_right_v(bridge_rect.point() - margin_x);
                let icon_rect = anchor.get_rect(icon_size);
                let width = vec2(icon_rect.w, 0.0);
                let start_2 = icon_rect.center() - width * 0.5;
                // let start_2 = start - width * 1.2;
                draw_line_thickness(start_2, start_2 + width, theme.cell_pad(), BACKGROUND);
                draw_blockade(
                    theme,
                    bridge_success,
                    color,
                    color_border,
                    start_2,
                    width,
                    false,
                    false,
                    false,
                );

                let anchor = Anchor::top_right_v(enabled_rect.point() - margin_x);
                let icon_rect = anchor.get_rect(icon_size);
                // let icon_rect = add_contour(icon_rect, -Vec2::splat(theme.cell_pad()));
                draw_rect(icon_rect, TRIANGLE);
                draw_rect_lines(icon_rect, 2.0, TRIANGLE_BORDER);
                let cell_rect = add_contour(icon_rect, -Vec2::splat(theme.cell_pad()));
                draw_rect(cell_rect, ENABLED_CELL);
                draw_rect_lines(cell_rect, 2.0, TRIANGLE_BORDER);

                let anchor = Anchor::top_right_v(isolated_rect.point() - margin_x);
                let icon_rect = anchor.get_rect(icon_size);
                let length = vec2(icon_rect.w, 0.0);
                let end = icon_rect.center() + length * 0.5;
                draw_rail(
                    end - length,
                    end,
                    theme,
                    isolated_success,
                    &Animation::new_disabled(),
                );
            }
        }
    }

    pub fn render_interactive(&self) {
        match self {
            Self::Solved { .. } => {}
            Self::Unsolved { tooltips, .. } => {
                for tooltip in tooltips {
                    match tooltip {
                        Tooltip::Hidden(_) => {}
                        Tooltip::Shown(tooltip) => {
                            render_tooltip(&tooltip, &TEXT_STYLE);
                        }
                    }
                }
            }
        }
    }

    // use state.cached_satisfaction instead?
    // pub fn is_solved(&self) -> bool {
    //     match self {
    //         SatisfactionPanel::Solved { .. } => true,
    //         SatisfactionPanel::Unsolved { .. } => false,
    //     }
    // }
}

pub fn get_tick_or_cross_rect(text_rect: &TextRect) -> Rect {
    let icon_size = text_rect.rect().h;
    let anchor = Anchor::top_right_v(text_rect.rect().point());
    let icon_rect = anchor.get_rect(vec2(icon_size, icon_size));
    icon_rect
}
pub fn get_icon_rect(tick_or_cross: &Rect) -> Rect {
    let icon_size = tick_or_cross.h;
    let anchor = Anchor::top_right_v(tick_or_cross.point());
    let icon_rect = anchor.get_rect(vec2(icon_size * 1.5, icon_size));
    icon_rect
}

pub fn render_tick_or_cross(icon_rect: Rect, enabled: bool, theme: &Theme) -> Rect {
    (if enabled { render_tick } else { render_cross })(icon_rect, theme)
}
//
// impl Widget for SatisfactionPanel {
//     fn rect(&self) -> Rect {
//         match self {
//             SatisfactionPanel::Solved { fake_rect, .. } => fake_rect.clone(),
//             SatisfactionPanel::Unsolved { texts, .. } => {
//                 get_tick_or_cross_rect(texts.first().unwrap())
//                     .combine_with(get_tick_or_cross_rect(texts.last().unwrap()))
//             }
//         }
//     }
//
//     fn set_rect(&mut self, _rect: Rect) {
//         unimplemented!()
//     }
// }
