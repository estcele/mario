use crate::math::{Rect, Vec2};

pub const COIN_W: f32 = 12.0;
pub const COIN_H: f32 = 14.0;
pub const COIN_LIFE: f32 = 0.5;
pub const COIN_POP_VY: f32 = -200.0;
pub const GRAVITY: f32 = 1500.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CoinState { Rising, Falling, Collected }

#[derive(Clone, Copy, Debug)]
pub struct Coin {
    pub rect: Rect,
    pub vel: Vec2,
    pub life: f32,
    pub state: CoinState,
}

impl Coin {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, COIN_W, COIN_H),
            vel: Vec2::new(0.0, COIN_POP_VY),
            life: COIN_LIFE,
            state: CoinState::Rising,
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        if self.state == CoinState::Collected {
            return true;
        }
        self.life -= dt;
        if self.life <= 0.0 {
            self.state = CoinState::Collected;
            return true;
        }
        self.vel.y += GRAVITY * dt;
        self.rect.y += self.vel.y * dt;
        if self.vel.y > 0.0 {
            self.state = CoinState::Falling;
        }
        false
    }

    pub fn collect(&mut self) {
        self.state = CoinState::Collected;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_starts_rising_with_pop_velocity() {
        let coin = Coin::spawn(Vec2::new(100.0, 200.0));
        assert_eq!(coin.state, CoinState::Rising);
        assert_eq!(coin.vel, Vec2::new(0.0, COIN_POP_VY));
        assert_eq!(coin.rect, Rect::new(100.0, 200.0, COIN_W, COIN_H));
        assert_eq!(coin.life, COIN_LIFE);
    }

    #[test]
    fn update_decreases_life() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        let initial_life = coin.life;
        coin.update(0.1);
        assert!(coin.life < initial_life);
    }

    #[test]
    fn update_expires_to_collected_after_life_zero() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        coin.update(COIN_LIFE + 0.1);
        assert_eq!(coin.state, CoinState::Collected);
    }

    #[test]
    fn update_returns_true_when_expired() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        let expired = coin.update(COIN_LIFE + 0.1);
        assert!(expired);
    }

    #[test]
    fn update_returns_false_while_alive() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        let alive = coin.update(0.1);
        assert!(!alive);
    }

    #[test]
    fn update_does_nothing_when_already_collected() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        coin.collect();
        let life_before = coin.life;
        let vel_before = coin.vel;
        let rect_before = coin.rect;
        coin.update(0.1);
        assert_eq!(coin.life, life_before);
        assert_eq!(coin.vel, vel_before);
        assert_eq!(coin.rect, rect_before);
    }

    #[test]
    fn update_velocity_changes_from_rising_to_falling() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        let dt: f32 = 0.01;
        loop {
            coin.update(dt);
            if coin.vel.y > 0.0 {
                break;
            }
            if coin.state == CoinState::Collected {
                panic!("coin collected before transitioning to falling");
            }
        }
        assert_eq!(coin.state, CoinState::Falling);
    }

    #[test]
    fn collect_sets_state_to_collected() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        coin.collect();
        assert_eq!(coin.state, CoinState::Collected);
    }

    #[test]
    fn update_after_collect_returns_true_immediately() {
        let mut coin = Coin::spawn(Vec2::new(0.0, 0.0));
        coin.collect();
        let result = coin.update(0.0);
        assert!(result);
    }
}