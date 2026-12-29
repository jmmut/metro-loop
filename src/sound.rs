use crate::DEFAULT_VOLUME;
use macroquad::audio::{PlaySoundParams, Sound, set_sound_volume};

#[derive(Debug)]
pub struct Sounds {
    available: Option<AvailableSounds>,
    pub volume: f32,
}

#[derive(Debug)]
struct AvailableSounds {
    pub _sound_incorrect: SoundConfig,
    pub sound_correct: SoundConfig,
    pub music_background: SoundConfig,
    pub music_background_intro: SoundConfig,
}

#[derive(Debug, Clone)]
struct SoundConfig {
    sound: Sound,
    volume_coef: f32,
}
impl SoundConfig {
    pub fn new(sound: Sound, volume_coef: f32) -> Self {
        Self { sound, volume_coef }
    }
}

impl Sounds {
    pub fn new_disabled() -> Sounds {
        Self {
            available: None,
            volume: 0.0,
        }
    }

    pub fn new(mut sounds: Vec<Sound>) -> Self {
        let n = size_of::<AvailableSounds>() / size_of::<SoundConfig>();
        if sounds.len() == 0 {
            Self::new_disabled()
        } else {
            assert_eq!(
                sounds.len(),
                n,
                "{} sounds were passed, but expected {}",
                sounds.len(),
                n
            );
            assert_eq!(sounds.len(), 4, "expected 4 sounds but got {:?}", sounds);
            let bg_intro = sounds.pop().unwrap();
            let bg = sounds.pop().unwrap();
            let correct = sounds.pop().unwrap();
            let incorrect = sounds.pop().unwrap();
            Self {
                available: Some(AvailableSounds {
                    _sound_incorrect: SoundConfig::new(incorrect, 0.2),
                    sound_correct: SoundConfig::new(correct, 0.1),
                    music_background: SoundConfig::new(bg, 1.0),
                    music_background_intro: SoundConfig::new(bg_intro, 1.0),
                }),
                volume: DEFAULT_VOLUME,
            }
        }
    }

    pub fn list(&self) -> Vec<&Sound> {
        self.list_sound_configs()
            .into_iter()
            .map(|sound_config| &sound_config.sound)
            .collect()
    }
    fn list_sound_configs(&self) -> Vec<&SoundConfig> {
        if let Some(available) = &self.available {
            vec![
                &available.sound_correct,
                &available._sound_incorrect,
                &available.music_background,
                &available.music_background_intro,
            ]
        } else {
            Vec::new()
        }
    }
    pub fn get_volume(&self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        for SoundConfig { sound, volume_coef } in self.list_sound_configs() {
            set_sound_volume(sound, self.volume * volume_coef);
        }
    }

    pub fn play_correct(&self) {
        if let Some(_available) = &self.available {
            // self.play_config(&_available.sound_correct)
        }
    }
    pub fn play_background(&self) {
        if let Some(available) = &self.available {
            self.play_config_looped(&available.music_background)
        }
    }
    pub fn play_background_intro(&self) {
        if let Some(available) = &self.available {
            self.play_config_looped(&available.music_background_intro)
        }
    }

    #[allow(unused)]
    fn play_config(&self, sound_config: &SoundConfig) {
        Self::play(&sound_config.sound, self.volume * sound_config.volume_coef)
    }
    fn play_config_looped(&self, sound_config: &SoundConfig) {
        Self::play_looped(&sound_config.sound, self.volume * sound_config.volume_coef)
    }

    pub fn play(sound: &Sound, volume: f32) {
        Self::play_params(sound, volume, false)
    }
    pub fn play_looped(sound: &Sound, volume: f32) {
        Self::play_params(sound, volume, true)
    }
    fn play_params(sound: &Sound, volume: f32, looped: bool) {
        macroquad::audio::play_sound(sound, PlaySoundParams { looped, volume });
    }

    pub fn stop_background(&self) {
        if let Some(available) = &self.available {
            Self::stop(&available.music_background.sound)
        }
    }
    pub fn stop(sound: &Sound) {
        macroquad::audio::stop_sound(&sound)
    }
}
