use macroquad::miniquad::date::now;
use macroquad::prelude::{Conf, next_frame};
use macroquad::rand::srand;
use metro_loop::level_history::GameTrack;
use metro_loop::theme::Theme;
use metro_loop::{
    AnyError, AnyResult, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_TITLE, DEFAULT_WINDOW_WIDTH,
    NextStage, STARTING_LEVEL, STARTING_SECTION, scenes,
};
use std::fmt::Display;
use std::str::FromStr;

#[macroquad::main(window_conf)]
async fn main() {
    if let Err(e) = fallible_main_sound().await {
        println!("Error: {}", e)
    }
}

async fn fallible_main_sound() -> AnyResult<()> {
    let seed = now() as u64;
    srand(seed);

    let args = parse_args()?;
    let mut theme = scenes::loading_screen(args.sound_enabled).await?;
    let res = fallible_main(args, &mut theme).await;
    let sounds = &mut theme.resources.sounds;
    let mut volume = sounds.get_volume();
    for _ in 0..4 {
        volume *= 0.5;
        sounds.set_volume(volume);
    }
    sounds.set_volume(0.0);
    res
}

async fn fallible_main(args: Args, theme: &mut Theme) -> AnyResult<()> {
    let mut game_track = GameTrack::new(args.section, args.level, &theme.resources.levels)?;
    let mut next_stage = NextStage::new_main_menu();
    loop {
        next_stage = match next_stage {
            NextStage::MainMenu {
                options,
                campaign,
                transition,
            } => scenes::main_menu(options, campaign, transition, theme).await?,
            NextStage::LevelSelector {
                campaign,
                transition,
            } => scenes::level_selector(campaign, transition, theme, &mut game_track).await?,
            NextStage::Play {
                campaign,
                transition,
            } => scenes::play(campaign, transition, theme, &mut game_track).await?,
            NextStage::Help => scenes::help(theme).await?,
            NextStage::Options { options } => scenes::options(options, theme).await?,
            NextStage::Quit => return Ok(()),
        };
        next_frame().await // necessary to stop using events from the previous scene
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: DEFAULT_WINDOW_TITLE.to_owned(),
        window_width: DEFAULT_WINDOW_WIDTH,
        window_height: DEFAULT_WINDOW_HEIGHT,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Eq, PartialEq, Debug)]
pub struct Args {
    section: i32,
    level: i32,
    sound_enabled: bool,
}

fn parse_args() -> Result<Args, AnyError> {
    let raw_args = std::env::args().collect::<Vec<_>>();
    parse_args_pure(&raw_args)
}

fn parse_args_pure<S: AsRef<str>>(raw_args: &Vec<S>) -> Result<Args, AnyError> {
    let (positional, flags) = split_positional(raw_args);
    let section: i32 = parse_as(&positional, 1, STARTING_SECTION)?;
    let level: i32 = parse_as(&positional, 2, STARTING_LEVEL)?;
    let sound_enabled = flags.iter().find(|e| e.as_ref() == "--no-sound").is_none();

    Ok(Args {
        section,
        level,
        sound_enabled,
    })
}

fn split_positional<S: AsRef<str>>(raw_args: &Vec<S>) -> (Vec<&S>, Vec<&S>) {
    let mut positional = Vec::new();
    let mut flags = Vec::new();
    for arg in raw_args {
        if arg.as_ref().starts_with("--") {
            flags.push(arg);
        } else {
            positional.push(arg);
        }
    }
    (positional, flags)
}

fn parse_as<T: FromStr, S: AsRef<str>>(raw_args: &[S], i: usize, default: T) -> Result<T, AnyError>
where
    <T as FromStr>::Err: Display,
{
    if let Some(level_arg) = raw_args.get(i) {
        let level_arg = level_arg.as_ref();
        level_arg.parse().map_err(|e| {
            let type_name = std::any::type_name::<T>();
            format!("error parsing '{}' as {}: {}", level_arg, type_name, e).into()
        })
    } else {
        Ok(default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args() {
        let input = vec!["metro-loop", "3", "4"];
        let parsed = parse_args_pure(&input).unwrap();
        assert_eq!(
            parsed,
            Args {
                section: 3,
                level: 4,
                sound_enabled: true
            }
        )
    }
    #[test]
    fn test_args_no_sound() {
        let input = vec!["metro-loop", "3", "--no-sound", "4"];
        let parsed = parse_args_pure(&input).unwrap();
        assert_eq!(
            parsed,
            Args {
                section: 3,
                level: 4,
                sound_enabled: false
            }
        )
    }
}
