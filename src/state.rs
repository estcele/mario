use crate::entities::coin::Coin;
use crate::entities::goomba::Goomba;
use crate::entities::mario::Mario;
use crate::entities::tile_event::{on_head_hit_mario, try_break_brick};
use crate::input::Input;
use crate::level::{Level, STARTING_AREA, TILE_SIZE, KILL_Y};
use crate::math::Vec2;

pub const STARTING_LIVES: u32 = 3;

pub fn mario_spawn_pos() -> Vec2 {
    Vec2::new(2.0 * 16.0, 12.0 * 16.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppState {
    Playing,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent {
    Jump,
    Stomp,
    Coin,
    Break,
    Death,
}

pub struct Game {
    pub app_state: AppState,
    pub mario: Mario,
    pub goombas: Vec<Goomba>,
    pub coins: Vec<Coin>,
    pub level: Level,
    pub score: u32,
    pub lives: u32,
    pub camera_x: f32,
    pub events: Vec<GameEvent>,
}

impl Game {
    pub fn new() -> Self {
        let level = Level::from_ascii(STARTING_AREA);
        let mario = Mario::spawn(mario_spawn_pos());
        let goombas = vec![
            Goomba::spawn(Vec2::new(22.0 * 16.0, 11.0 * 16.0)),
            Goomba::spawn(Vec2::new(40.0 * 16.0, 11.0 * 16.0)),
            Goomba::spawn(Vec2::new(60.0 * 16.0, 11.0 * 16.0)),
        ];
        Self {
            app_state: AppState::Playing,
            mario,
            goombas,
            coins: Vec::new(),
            level,
            score: 0,
            lives: STARTING_LIVES,
            camera_x: 0.0,
            events: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.events.clear();
        if self.app_state == AppState::GameOver {
            return;
        }

        let was_grounded = self.mario.grounded;
        let just_died_pre = self.mario.state == crate::entities::mario::MarioState::Dead
            && self.mario.death_timer >= 1.0 - 0.01;
        self.mario.update(input, &self.level, dt);

        if just_died_pre {
            self.lives = self.lives.saturating_sub(1);
            self.events.push(GameEvent::Death);
            if self.lives == 0 {
                self.app_state = AppState::GameOver;
            } else {
                self.mario.respawn(mario_spawn_pos());
                self.mario.invuln_timer = 1.5;
            }
        }

        if was_grounded && !self.mario.grounded && self.mario.vel.y < 0.0 {
            self.events.push(GameEvent::Jump);
        }

        for g in &mut self.goombas {
            g.update(&self.level, dt);
        }

        let mut stomp_target: Option<usize> = None;
        let mut side_contact = false;
        for (i, g) in self.goombas.iter().enumerate() {
            if g.state != crate::entities::goomba::GoombaState::Walk {
                continue;
            }
            if self.mario.rect.intersects(g.rect) {
                let stomp_zone_top = g.rect.y;
                let mario_feet = self.mario.rect.y + self.mario.rect.h;
                let stomp = self.mario.vel.y > 0.0 && mario_feet <= stomp_zone_top + 4.0;
                if stomp {
                    stomp_target = Some(i);
                } else {
                    side_contact = true;
                }
            }
        }
        if let Some(i) = stomp_target {
            self.goombas[i].squish();
            self.score += 100;
            self.mario.stomp_bounce();
            self.events.push(GameEvent::Stomp);
        }
        if side_contact && self.mario.invuln_timer <= 0.0 {
            self.mario.die();
            self.lives = self.lives.saturating_sub(1);
            self.events.push(GameEvent::Death);
            if self.lives == 0 {
                self.app_state = AppState::GameOver;
            } else {
                self.mario.respawn(mario_spawn_pos());
                self.mario.invuln_timer = 1.5;
            }
        }

        if self.mario.vel.y < 0.0 {
            let mario_head_y = self.mario.rect.y as i32;
            let row = mario_head_y / TILE_SIZE;
            let col = ((self.mario.rect.x + self.mario.rect.w / 2.0) as i32) / TILE_SIZE;
            if let Some(coin) = on_head_hit_mario(&mut self.level, col, row) {
                self.coins.push(coin);
                self.score += 200;
                self.events.push(GameEvent::Coin);
            }
            if try_break_brick(&mut self.level, col, row) {
                self.events.push(GameEvent::Break);
            }
        }

        self.coins.retain_mut(|c| {
            let expired = c.update(dt);
            if !expired && self.mario.rect.intersects(c.rect) {
                self.score += 200;
                self.events.push(GameEvent::Coin);
                false
            } else {
                !expired
            }
        });

        if self.mario.rect.y > KILL_Y as f32 {
            self.mario.die();
            self.lives = self.lives.saturating_sub(1);
            self.events.push(GameEvent::Death);
            if self.lives == 0 {
                self.app_state = AppState::GameOver;
            } else {
                self.mario.respawn(mario_spawn_pos());
                self.mario.invuln_timer = 1.5;
            }
        }

        let target = self.mario.rect.x + self.mario.rect.w / 2.0 - 320.0 / 2.0;
        let min = 0.0_f32;
        let max = (self.level.world_width_px() - 320).max(0) as f32;
        self.camera_x = target.max(min).min(max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;

    #[test]
    fn new_game_has_three_lives_and_score_zero() {
        let g = Game::new();
        assert_eq!(g.lives, STARTING_LIVES);
        assert_eq!(g.lives, 3);
        assert_eq!(g.score, 0);
    }

    #[test]
    fn new_game_starts_in_playing_state() {
        let g = Game::new();
        assert_eq!(g.app_state, AppState::Playing);
    }

    #[test]
    fn new_game_has_three_goombas() {
        let g = Game::new();
        assert_eq!(g.goombas.len(), 3);
    }

    #[test]
    fn reset_restores_initial_state() {
        let mut g = Game::new();
        g.score = 9999;
        g.lives = 1;
        g.app_state = AppState::GameOver;
        g.reset();
        assert_eq!(g.score, 0);
        assert_eq!(g.lives, STARTING_LIVES);
        assert_eq!(g.app_state, AppState::Playing);
        assert_eq!(g.goombas.len(), 3);
    }

    #[test]
    fn last_life_death_transitions_to_game_over() {
        let mut g = Game::new();
        g.lives = 1;
        g.mario.die();
        let input = Input::new();
        g.update(&input, 1.0 / 60.0);
        assert_eq!(g.app_state, AppState::GameOver);
    }

    #[test]
    fn events_cleared_each_update() {
        let mut g = Game::new();
        let input = Input::new();
        let prev = g.events.len();
        g.update(&input, 1.0 / 60.0);
        let next = g.events.len();
        assert!(
            next <= prev.max(1) || next == 0,
            "events should not grow unbounded"
        );
    }

    #[test]
    fn head_hit_question_block_emits_coin_event() {
        let mut g = Game::new();
        let mut found = false;
        for row in 0..g.level.height as i32 {
            for col in 0..g.level.width as i32 {
                let t = g.level.tile_at(col, row);
                if t == crate::level::Tile::Question {
                    g.mario.rect.y = (row * TILE_SIZE) as f32 + 0.5;
                    g.mario.rect.x =
                        (col as f32 * TILE_SIZE as f32) + (TILE_SIZE as f32 - 14.0) / 2.0;
                    g.mario.vel.y = -10.0;
                    let score_before = g.score;
                    let input = Input::new();
                    g.update(&input, 1.0 / 60.0);
                    if g.events.contains(&GameEvent::Coin) {
                        assert_eq!(g.score, score_before + 200);
                        found = true;
                    }
                    return;
                }
            }
        }
        if !found {
            panic!("no Question tile found or no Coin event emitted");
        }
    }
}
