use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

#[derive(Clone)]
pub struct AudioResources {
    pub bgm: Option<Sound>,
    pub jump: Option<Sound>,
    pub stomp: Option<Sound>,
    pub coin: Option<Sound>,
    pub break_block: Option<Sound>,
    pub death: Option<Sound>,
    pub bgm_playing: bool,
}

const BGM_BYTES: &[u8] = include_bytes!("../assets/audio/bgm.wav");
const JUMP_BYTES: &[u8] = include_bytes!("../assets/audio/jump.wav");
const STOMP_BYTES: &[u8] = include_bytes!("../assets/audio/stomp.wav");
const COIN_BYTES: &[u8] = include_bytes!("../assets/audio/coin.wav");
const BREAK_BYTES: &[u8] = include_bytes!("../assets/audio/break.wav");
const DEATH_BYTES: &[u8] = include_bytes!("../assets/audio/death.wav");

pub async fn init_audio() -> AudioResources {
    AudioResources {
        bgm: load_sound_from_bytes(BGM_BYTES).await.ok(),
        jump: load_sound_from_bytes(JUMP_BYTES).await.ok(),
        stomp: load_sound_from_bytes(STOMP_BYTES).await.ok(),
        coin: load_sound_from_bytes(COIN_BYTES).await.ok(),
        break_block: load_sound_from_bytes(BREAK_BYTES).await.ok(),
        death: load_sound_from_bytes(DEATH_BYTES).await.ok(),
        bgm_playing: false,
    }
}

pub fn start_bgm(a: &mut AudioResources) {
    if let Some(s) = a.bgm.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: true,
                volume: 0.5,
            },
        );
        a.bgm_playing = true;
    }
}

pub fn stop_bgm(a: &mut AudioResources) {
    if let Some(s) = a.bgm.clone() {
        if a.bgm_playing {
            stop_sound(&s);
            a.bgm_playing = false;
        }
    }
}

pub fn play_jump(a: &AudioResources) {
    if let Some(s) = a.jump.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: false,
                volume: 0.7,
            },
        );
    }
}

pub fn play_stomp(a: &AudioResources) {
    if let Some(s) = a.stomp.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: false,
                volume: 0.7,
            },
        );
    }
}

pub fn play_coin(a: &AudioResources) {
    if let Some(s) = a.coin.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: false,
                volume: 0.7,
            },
        );
    }
}

pub fn play_break_block(a: &AudioResources) {
    if let Some(s) = a.break_block.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: false,
                volume: 0.7,
            },
        );
    }
}

pub fn play_death(a: &AudioResources) {
    if let Some(s) = a.death.clone() {
        play_sound(
            &s,
            PlaySoundParams {
                looped: false,
                volume: 0.7,
            },
        );
    }
}
