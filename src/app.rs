use crate::audio::{self, AudioResources};
use crate::input::{poll_input, Input};
use crate::render::{self, RenderResources};
use crate::state::{AppState, Game, GameEvent};

pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const INTERNAL_W: i32 = 320;
pub const INTERNAL_H: i32 = 192;

pub async fn run() {
    let mut game = Game::new();
    let res = render::init_resources().await;
    let mut audio = audio::init_audio().await;
    audio::start_bgm(&mut audio);

    let mut input = Input::new();
    let mut accumulator = 0.0_f32;

    loop {
        let frame_dt = macroquad::prelude::get_frame_time();
        accumulator += frame_dt;
        poll_input(&mut input);
        if input.quit_pressed { break; }

        let mut steps = 0;
        while accumulator >= FIXED_DT && steps < 5 {
            game.update(&input, FIXED_DT);
            for ev in game.events.drain(..) {
                match ev {
                    GameEvent::Jump => audio::play_jump(&audio),
                    GameEvent::Stomp => audio::play_stomp(&audio),
                    GameEvent::Coin => audio::play_coin(&audio),
                    GameEvent::Break => audio::play_break_block(&audio),
                    GameEvent::Death => audio::play_death(&audio),
                }
            }
            accumulator -= FIXED_DT;
            steps += 1;
        }

        if game.app_state == AppState::GameOver {
            audio::stop_bgm(&mut audio);
            if input.restart_pressed {
                game.reset();
                audio::start_bgm(&mut audio);
            }
        }

        render::draw_frame(&game, &res);
        macroquad::prelude::next_frame().await;
    }
}
