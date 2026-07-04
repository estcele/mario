use crate::collision;
use crate::collision::HitSide;
use crate::input::Input;
use crate::level::Level;
use crate::math::{Rect, Vec2};
use crate::physics;

pub const MARIO_W: f32 = 14.0;
pub const MARIO_H: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioState {
    Idle,
    Run,
    Jump,
    Fall,
    Dead,
}

#[derive(Clone, Copy, Debug)]
pub struct Mario {
    pub rect: Rect,
    pub vel: Vec2,
    pub state: MarioState,
    pub grounded: bool,
    pub facing_right: bool,
    pub invuln_timer: f32,
    pub death_timer: f32,
}

impl Mario {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, MARIO_W, MARIO_H),
            vel: Vec2::zero(),
            state: MarioState::Idle,
            grounded: false,
            facing_right: true,
            invuln_timer: 0.0,
            death_timer: 0.0,
        }
    }

    pub fn update(&mut self, input: &Input, level: &Level, dt: f32) {
        match self.state {
            MarioState::Dead => {
                self.death_timer -= dt;
                physics::apply_gravity(&mut self.vel.y, dt);
                physics::clamp_fall_speed(&mut self.vel.y);
                self.rect.x += self.vel.x * dt;
                self.rect.y += self.vel.y * dt;
            }
            _ => {
                let dir: i8 = if input.left {
                    -1
                } else if input.right {
                    1
                } else {
                    0
                };
                physics::apply_acceleration(&mut self.vel.x, dir, dt);
                if dir == 0 {
                    physics::apply_friction(&mut self.vel.x, dt);
                }
                if dir != 0 {
                    self.facing_right = dir > 0;
                }

                physics::apply_gravity(&mut self.vel.y, dt);
                physics::clamp_fall_speed(&mut self.vel.y);

                physics::cut_jump_if_button_released(&mut self.vel.y, input.jump_held);

                if input.jump_pressed && self.grounded && self.vel.y >= 0.0 {
                    self.vel.y = physics::JUMP_VELOCITY;
                    self.grounded = false;
                }

                let _h_hit = collision::resolve_horizontal(
                    &mut self.rect,
                    &mut self.vel.x,
                    level,
                    dt,
                );
                self.grounded = false;
                let v_hit = collision::resolve_vertical(
                    &mut self.rect,
                    &mut self.vel.y,
                    &mut self.grounded,
                    level,
                    dt,
                );

                self.state = match self.state {
                    MarioState::Dead => MarioState::Dead,
                    _ => {
                        if self.grounded {
                            if self.vel.x.abs() > 1.0 {
                                MarioState::Run
                            } else {
                                MarioState::Idle
                            }
                        } else if self.vel.y < 0.0 {
                            MarioState::Jump
                        } else {
                            MarioState::Fall
                        }
                    }
                };

                if v_hit.side == HitSide::Bottom {
                }
            }
        }
    }

    pub fn die(&mut self) {
        if self.state != MarioState::Dead {
            self.state = MarioState::Dead;
            self.vel = Vec2::new(0.0, -300.0);
            self.death_timer = 1.0;
        }
    }

    pub fn respawn(&mut self, pos: Vec2) {
        self.rect = Rect::new(pos.x, pos.y, MARIO_W, MARIO_H);
        self.vel = Vec2::zero();
        self.state = MarioState::Idle;
        self.grounded = false;
        self.facing_right = true;
        self.invuln_timer = 1.5;
        self.death_timer = 0.0;
    }

    pub fn stomp_bounce(&mut self) {
        self.vel.y = -200.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{Input, KeyState};
    use crate::level::fixture_level;

    fn ks(left: bool, right: bool, jump: bool) -> KeyState {
        KeyState {
            left,
            right,
            jump,
            restart: false,
            quit: false,
        }
    }

    fn fresh_input() -> Input {
        Input::new()
    }

    fn empty_level() -> Level {
        Level::from_ascii(&[b"....."])
    }

    fn grounded_mario(x: f32) -> Mario {
        let mut m = Mario::spawn(Vec2::new(x, 48.0));
        m.grounded = true;
        m.vel.y = 0.0;
        m
    }

    #[test]
    fn spawn_sets_idle_state_and_position() {
        let m = Mario::spawn(Vec2::new(50.0, 100.0));
        assert_eq!(m.state, MarioState::Idle);
        assert_eq!(m.rect, Rect::new(50.0, 100.0, MARIO_W, MARIO_H));
        assert_eq!(m.vel, Vec2::zero());
        assert!(!m.grounded);
        assert!(m.facing_right);
        assert_eq!(m.invuln_timer, 0.0);
        assert_eq!(m.death_timer, 0.0);
    }

    #[test]
    fn update_idle_when_no_input() {
        let mut m = grounded_mario(5.0);
        let input = fresh_input();
        let level = fixture_level();
        for _ in 0..10 {
            m.update(&input, &level, 1.0 / 60.0);
            m.grounded = true;
            m.vel.y = 0.0;
        }
        assert_eq!(m.state, MarioState::Idle);
    }

    #[test]
    fn update_run_when_moving_right() {
        let mut m = grounded_mario(5.0);
        let mut input = fresh_input();
        input.update_from(ks(false, true, false));
        let level = fixture_level();
        for _ in 0..5 {
            m.update(&input, &level, 1.0 / 60.0);
            m.grounded = true;
        }
        assert_eq!(m.state, MarioState::Run);
        assert!(m.vel.x > 0.0);
    }

    #[test]
    fn update_facing_right_changes_to_left_when_input_left() {
        let mut m = grounded_mario(0.0);
        assert!(m.facing_right);
        let mut input = fresh_input();
        input.update_from(ks(true, false, false));
        let level = empty_level();
        for _ in 0..5 {
            m.update(&input, &level, 1.0 / 60.0);
            m.grounded = true;
        }
        assert!(!m.facing_right);
    }

    #[test]
    fn update_jump_state_when_jump_pressed_while_grounded() {
        let mut m = grounded_mario(0.0);
        assert!(m.grounded);
        let mut input = fresh_input();
        input.update_from(ks(false, false, true));
        let level = empty_level();
        m.update(&input, &level, 1.0 / 60.0);
        assert_eq!(m.state, MarioState::Jump);
        assert_eq!(m.vel.y, physics::JUMP_VELOCITY);
    }

    #[test]
    fn update_landing_transitions_to_idle() {
        let mut m = Mario::spawn(Vec2::new(0.0, 0.0));
        let input = fresh_input();
        let level = fixture_level();
        let mut landed = false;
        for _ in 0..500 {
            m.update(&input, &level, 1.0 / 60.0);
            if m.grounded && m.state == MarioState::Idle {
                landed = true;
                break;
            }
        }
        assert!(landed, "Mario should land and transition to Idle");
    }

    #[test]
    fn die_sets_state_dead_and_death_timer_one() {
        let mut m = grounded_mario(0.0);
        m.die();
        assert_eq!(m.state, MarioState::Dead);
        assert_eq!(m.death_timer, 1.0);
        assert!(m.vel.y < 0.0);
    }

    #[test]
    fn stomp_bounce_sets_negative_vel_y() {
        let mut m = grounded_mario(0.0);
        m.vel.y = 0.0;
        m.stomp_bounce();
        assert!(m.vel.y < 0.0);
    }

    #[test]
    fn respawn_resets_state_position_and_lives_timers() {
        let mut m = grounded_mario(50.0);
        m.death_timer = 1.0;
        m.invuln_timer = 0.0;
        m.die();
        let new_pos = Vec2::new(10.0, 20.0);
        m.respawn(new_pos);
        assert_eq!(m.state, MarioState::Idle);
        assert_eq!(m.rect, Rect::new(10.0, 20.0, MARIO_W, MARIO_H));
        assert_eq!(m.vel, Vec2::zero());
        assert!(!m.grounded);
        assert!(m.facing_right);
        assert_eq!(m.death_timer, 0.0);
        assert_eq!(m.invuln_timer, 1.5);
    }

    #[test]
    fn update_in_dead_state_applies_gravity_but_no_input_response() {
        let mut m = grounded_mario(10.0);
        m.die();
        let vel_x_before = m.vel.x;
        let mut input = fresh_input();
        input.update_from(ks(false, true, false));
        let level = empty_level();
        for _ in 0..30 {
            m.update(&input, &level, 1.0 / 60.0);
        }
        assert_eq!(m.state, MarioState::Dead);
        assert_eq!(m.vel.x, vel_x_before);
        assert!(m.vel.y > 0.0);
    }
}
