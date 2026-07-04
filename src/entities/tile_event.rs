use crate::entities::coin::Coin;
use crate::level::{Level, Tile};
use crate::math::Vec2;

pub fn on_head_hit_mario(level: &mut Level, col: i32, row: i32) -> Option<Coin> {
    if level.tile_at(col, row) == Tile::Question {
        level.set_tile_at(col, row, Tile::Brick);
        let wx = (col as f32) * crate::level::TILE_SIZE as f32 + 2.0;
        let wy = (row as f32) * crate::level::TILE_SIZE as f32 - 14.0;
        Some(Coin::spawn(Vec2::new(wx, wy)))
    } else {
        None
    }
}

pub fn try_break_brick(level: &mut Level, col: i32, row: i32) -> bool {
    if level.tile_at(col, row) == Tile::Brick {
        level.set_tile_at(col, row, Tile::Empty);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_hit_question_spawns_coin_and_replaces_with_brick() {
        let mut level = Level::from_ascii(&[b"?", b"?"]);
        let coin = on_head_hit_mario(&mut level, 0, 0);
        assert!(coin.is_some());
        assert_eq!(level.tile_at(0, 0), Tile::Brick);
    }

    #[test]
    fn head_hit_question_row1_spawns_coin() {
        let mut level = Level::from_ascii(&[b"?", b"?"]);
        let coin = on_head_hit_mario(&mut level, 0, 1);
        assert!(coin.is_some());
        assert_eq!(level.tile_at(0, 1), Tile::Brick);
    }

    #[test]
    fn head_hit_brick_returns_none() {
        let mut level = Level::from_ascii(&[b"B"]);
        let coin = on_head_hit_mario(&mut level, 0, 0);
        assert!(coin.is_none());
    }

    #[test]
    fn head_hit_empty_returns_none() {
        let mut level = Level::from_ascii(&[b"."]);
        let coin = on_head_hit_mario(&mut level, 0, 0);
        assert!(coin.is_none());
    }

    #[test]
    fn head_hit_question_twice_returns_none_second_time() {
        let mut level = Level::from_ascii(&[b"?"]);
        let first = on_head_hit_mario(&mut level, 0, 0);
        assert!(first.is_some());
        let second = on_head_hit_mario(&mut level, 0, 0);
        assert!(second.is_none());
    }

    #[test]
    fn try_break_brick_removes_brick() {
        let mut level = Level::from_ascii(&[b"B"]);
        let result = try_break_brick(&mut level, 0, 0);
        assert!(result);
        assert_eq!(level.tile_at(0, 0), Tile::Empty);
    }

    #[test]
    fn try_break_brick_on_non_brick_returns_false() {
        let mut level = Level::from_ascii(&[b"G"]);
        let result = try_break_brick(&mut level, 0, 0);
        assert!(!result);
        assert_eq!(level.tile_at(0, 0), Tile::Ground);
    }

    #[test]
    fn try_break_brick_on_question_returns_false() {
        let mut level = Level::from_ascii(&[b"?"]);
        let result = try_break_brick(&mut level, 0, 0);
        assert!(!result);
        assert_eq!(level.tile_at(0, 0), Tile::Question);
    }
}