# Audio & Sound Effects (macroquad::audio)

## Loading & Playing SFX (WAV / OGG)
Keep macroquad::audio strictly inside src/platform/. Trigger sounds in render / platform by reacting to Vec<GameEvent> returned by world.tick().

    use macroquad::audio::{load_sound, play_sound, play_sound_once, PlaySoundParams, Sound};

    // Load sound asynchronously during asset initialization
    pub async fn load_sfx(path: &str) -> Result<Sound, macroquad::Error> {
        load_sound(path).await
    }

    // Fire-and-forget SFX (hits, sword swings, item pickup)
    pub fn trigger_sfx(sound: &Sound) {
        play_sound_once(sound);
    }

    // Controlled volume or looping BGM
    pub fn play_bgm(music: &Sound, volume: f32) {
        play_sound(
            music,
            PlaySoundParams {
                looped: true,
                volume: volume.clamp(0.0, 1.0),
            },
        );
    }
