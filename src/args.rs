use crate::{AnyError, STARTING_LEVEL, STARTING_SECTION};
use std::fmt::Display;
use std::str::FromStr;

#[derive(Eq, PartialEq, Debug)]
pub struct Args {
    pub section: i32,
    pub level: i32,
    pub sound_enabled: bool,
}

pub fn parse_args() -> Result<Args, AnyError> {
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
