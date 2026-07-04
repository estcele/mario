use crate::level::{Level, TILE_SIZE};
use crate::math::{Rect, Vec2};
use crate::physics;

pub const GOOMBA_W: f32 = 14.0;
pub const GOOMBA_H: f32 = 14.0;
pub const GOOMBA_SPEED: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoombaState {
    Walk,
    Squish,
    Dead,
}

#[derive(Clone, Copy, Debug)]
pub struct Goomba {
    pub rect: Rect,
    pub vel: Vec2,
    pub state: GoombaState,
    pub squish_timer: f32,
}

fn tile_solid_ahead_x(level: &Level, rect: &Rect, dir_x: i32) -> bool {
    let probe_x = if dir_x < 0 {
        rect.x
    } else {
        rect.x + rect.w
    };
    let col = (probe_x / TILE_SIZE as f32).floor() as i32;
    let top = (rect.y / TILE_SIZE as f32).floor() as i32;
    let row_bottom = ((rect.y + rect.h * 0.5) / TILE_SIZE as f32).floor() as i32;
    for row in top..=row_bottom {
        if level.is_solid_at(col, row) {
            return true;
        }
    }
    false
}

fn try_step_x(rect: &mut Rect, vel: &mut f32, dt: f32, level: &Level) -> bool {
    if *vel == 0.0 {
        return false;
    }
    let dir = vel.signum() as i32;
    let step = *vel * dt;
    rect.x += step;
    let col_at_x = if dir < 0 {
        (rect.x / TILE_SIZE as f32).floor() as i32
    } else {
        ((rect.x + rect.w - 0.001) / TILE_SIZE as f32).floor() as i32 + 1
    };
    let row_top = (rect.y / TILE_SIZE as f32).floor() as i32;
    let row_bottom = ((rect.y + rect.h * 0.5) / TILE_SIZE as f32).floor() as i32;
    let mut blocked = false;
    for row in row_top..=row_bottom {
        if level.is_solid_at(col_at_x, row) {
            blocked = true;
            break;
        }
    }
    if blocked {
        rect.x -= step;
        *vel = 0.0;
        return true;
    }
    false
}

fn try_step_y(rect: &mut Rect, vel: &mut f32, dt: f32, level: &Level) -> bool {
    if *vel == 0.0 {
        return false;
    }
    let step = *vel * dt;
    rect.y += step;
    if *vel > 0.0 {
        let row = ((rect.y + rect.h) / TILE_SIZE as f32).ceil() as i32;
        let left = (rect.x / TILE_SIZE as f32).floor() as i32;
        let right = ((rect.x + rect.w - 0.001) / TILE_SIZE as f32).floor() as i32;
        let mut blocked = false;
        for col in left..=right {
            if level.is_solid_at(col, row) {
                blocked = true;
                break;
            }
        }
        if blocked {
            rect.y -= step;
            *vel = 0.0;
            return true;
        }
        false
    } else {
        let row = (rect.y / TILE_SIZE as f32).floor() as i32;
        let left = (rect.x / TILE_SIZE as f32).floor() as i32;
        let right = ((rect.x + rect.w - 0.001) / TILE_SIZE as f32).floor() as i32;
        let mut blocked = false;
        for col in left..=right {
            if level.is_solid_at(col, row) {
                blocked = true;
                break;
            }
        }
        if blocked {
            rect.y -= step;
            *vel = 0.0;
            return true;
        }
        false
    }
}

impl Goomba {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, GOOMBA_W, GOOMBA_H),
            vel: Vec2::new(-GOOMBA_SPEED, 0.0),
            state: GoombaState::Walk,
            squish_timer: 0.0,
        }
    }

    pub fn squish(&mut self) {
        self.state = GoombaState::Squish;
        self.squish_timer = 0.25;
        self.vel = Vec2::zero();
    }

    pub fn update(&mut self, level: &Level, dt: f32) {
        match self.state {
            GoombaState::Walk => {
                let grounded = tile_solid_below(level, &self.rect);

                let dir_x = self.vel.x.signum() as i32;
                if dir_x != 0 && grounded {
                    let ahead_col = if dir_x < 0 {
                        (self.rect.x / TILE_SIZE as f32).floor() as i32 - 1
                    } else {
                        ((self.rect.x + self.rect.w) / TILE_SIZE as f32).floor() as i32 + 1
                    };
                    let feet_row = ((self.rect.y + self.rect.h) / TILE_SIZE as f32).floor() as i32;
                    if !level.is_solid_at(ahead_col, feet_row)
                        && !level.is_solid_at(ahead_col, feet_row + 1)
                    {
                        self.vel.x = -self.vel.x;
                    }
                }

                physics::apply_gravity(&mut self.vel.y, dt);
                physics::clamp_fall_speed(&mut self.vel.y);

                try_step_y(&mut self.rect, &mut self.vel.y, dt, level);
                let dir_x2 = self.vel.x.signum() as i32;
                if !try_step_x(&mut self.rect, &mut self.vel.x, dt, level)
                    && self.vel.x != 0.0
                    && dir_x2 != 0
                    && tile_solid_ahead_x(level, &self.rect, dir_x2)
                {
                    self.vel.x = -self.vel.x;
                }
            }
            GoombaState::Squish => {
                self.squish_timer -= dt;
                if self.squish_timer <= 0.0 {
                    self.state = GoombaState::Dead;
                }
            }
            GoombaState::Dead => {}
        }
    }
}

fn tile_solid_below(level: &Level, rect: &Rect) -> bool {
    let row = ((rect.y + rect.h) / TILE_SIZE as f32).floor() as i32;
    let left = (rect.x / TILE_SIZE as f32).floor() as i32;
    let right = ((rect.x + rect.w - 0.001) / TILE_SIZE as f32).floor() as i32;
    for col in left..=right {
        if level.is_solid_at(col, row) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_ground() -> Level {
        Level::from_ascii(&[
            b".....",
            b".....",
            b".....",
            b".....",
            b"GGGGG",
        ])
    }

    fn isolated_block() -> Level {
        Level::from_ascii(&[
            b".....",
            b".....",
            b".....",
            b".....",
            b"..G..",
        ])
    }

    fn wall_left() -> Level {
        Level::from_ascii(&[
            b".....",
            b".....",
            b".....",
            b"G....",
            b"GGGGG",
        ])
    }

    #[test]
    fn spawn_starts_walk_state_with_left_velocity() {
        let g = Goomba::spawn(Vec2::new(32.0, 50.0));
        assert_eq!(g.state, GoombaState::Walk);
        assert_eq!(g.vel.x, -GOOMBA_SPEED);
        assert_eq!(g.vel.y, 0.0);
        assert_eq!(g.squish_timer, 0.0);
    }

    #[test]
    fn update_walks_left_by_default() {
        let mut g = Goomba::spawn(Vec2::new(32.0, 50.0));
        let level = open_ground();
        let before_x = g.rect.x;
        let tick = 1.0 / 60.0;
        for _ in 0..5 {
            g.update(&level, tick);
        }
        assert!(g.rect.x < before_x);
        assert!(g.vel.x < 0.0);
    }

    #[test]
    fn update_reverses_at_wall() {
        let mut g = Goomba::spawn(Vec2::new(16.0, 50.0));
        let level = wall_left();
        let tick = 1.0 / 60.0;
        let initial_vel_x = g.vel.x;
        let mut reversed = false;
        for _ in 0..60 {
            g.update(&level, tick);
            if g.vel.x.signum() != initial_vel_x.signum() {
                reversed = true;
                break;
            }
        }
        assert!(reversed);
    }

    #[test]
    fn update_reverses_at_ledge() {
        let level = isolated_block();
        let mut g = Goomba::spawn(Vec2::new(2.0 * TILE_SIZE as f32, 50.0));
        let tick = 1.0 / 60.0;
        let initial_vel_x = g.vel.x;
        let mut reversed = false;
        for _ in 0..30 {
            g.update(&level, tick);
            if g.vel.x.signum() != initial_vel_x.signum() {
                reversed = true;
                break;
            }
        }
        assert!(reversed);
    }

    #[test]
    fn squish_transitions_to_squish_state_with_timer() {
        let mut g = Goomba::spawn(Vec2::new(32.0, 50.0));
        g.squish();
        assert_eq!(g.state, GoombaState::Squish);
        assert!(g.squish_timer > 0.0);
        assert_eq!(g.vel, Vec2::zero());
    }

    #[test]
    fn squish_state_transitions_to_dead_after_timer_expires() {
        let mut g = Goomba::spawn(Vec2::new(32.0, 50.0));
        let level = open_ground();
        g.squish();
        let tick = 1.0 / 60.0;
        for _ in 0..60 {
            g.update(&level, tick);
        }
        assert_eq!(g.state, GoombaState::Dead);
    }

    #[test]
    fn dead_state_does_nothing() {
        let mut g = Goomba::spawn(Vec2::new(32.0, 50.0));
        g.state = GoombaState::Dead;
        g.vel = Vec2::new(123.0, -50.0);
        g.squish_timer = 99.0;
        let level = open_ground();
        let before_rect = g.rect;
        let before_vel = g.vel;
        let before_timer = g.squish_timer;
        g.update(&level, 1.0 / 60.0);
        assert_eq!(g.rect, before_rect);
        assert_eq!(g.vel, before_vel);
        assert_eq!(g.squish_timer, before_timer);
    }
}
