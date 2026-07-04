use crate::level::Level;
use crate::math::Rect;

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w
        && a.x + a.w > b.x
        && a.y < b.y + b.h
        && a.y + a.h > b.y
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitSide {
    Left,
    Right,
    Top,
    Bottom,
    None,
}

#[derive(Clone, Copy, Debug)]
pub struct HitInfo {
    pub side: HitSide,
    pub tile_rect: Rect,
}

pub fn resolve_horizontal(
    rect: &mut Rect,
    vel_x: &mut f32,
    level: &Level,
    dt: f32,
) -> HitInfo {
    let candidate = Rect::new(rect.x + *vel_x * dt, rect.y, rect.w, rect.h);
    for tile in level.solid_tile_rects() {
        if overlaps(candidate, tile) {
            if *vel_x > 0.0 {
                rect.x = tile.x - rect.w;
            } else if *vel_x < 0.0 {
                rect.x = tile.x + tile.w;
            }
            *vel_x = 0.0;
            return HitInfo {
                side: if candidate.x < rect.x {
                    HitSide::Left
                } else {
                    HitSide::Right
                },
                tile_rect: tile,
            };
        }
    }
    rect.x = candidate.x;
    HitInfo {
        side: HitSide::None,
        tile_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
    }
}

pub fn resolve_vertical(
    rect: &mut Rect,
    vel_y: &mut f32,
    grounded: &mut bool,
    level: &Level,
    dt: f32,
) -> HitInfo {
    let candidate = Rect::new(rect.x, rect.y + *vel_y * dt, rect.w, rect.h);
    for tile in level.solid_tile_rects() {
        if overlaps(candidate, tile) {
            if *vel_y > 0.0 {
                rect.y = tile.y - rect.h;
                *grounded = true;
            } else if *vel_y < 0.0 {
                rect.y = tile.y + tile.h;
            }
            *vel_y = 0.0;
            return HitInfo {
                side: if candidate.y < rect.y {
                    HitSide::Bottom
                } else {
                    HitSide::Top
                },
                tile_rect: tile,
            };
        }
    }
    rect.y = candidate.y;
    HitInfo {
        side: HitSide::None,
        tile_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TS: f32 = 16.0;

    fn empty_level() -> Level {
        Level::from_ascii(&[b"....."])
    }

    fn tile_on_right() -> Level {
        Level::from_ascii(&[b"GG"])
    }

    fn tile_below() -> Level {
        Level::from_ascii(&[b"...", b"..G"])
    }

    #[test]
    fn resolve_horizontal_no_collision_moves_freely() {
        let level = empty_level();
        let mut rect = Rect::new(0.0, 0.0, 5.0, 5.0);
        let mut vel_x = 10.0;
        let _hit = resolve_horizontal(&mut rect, &mut vel_x, &level, 1.0);
        assert_eq!(rect.x, 10.0);
        assert_eq!(vel_x, 10.0);
    }

    #[test]
    fn resolve_horizontal_hits_right_wall() {
        let level = tile_on_right();
        let mut rect = Rect::new(10.0, 0.0, 5.0, 5.0);
        let mut vel_x = 20.0;
        let _hit = resolve_horizontal(&mut rect, &mut vel_x, &level, 1.0);
        assert_eq!(rect.x, TS - 5.0);
        assert_eq!(vel_x, 0.0);
    }

    #[test]
    fn resolve_horizontal_hits_left_wall() {
        let level = Level::from_ascii(&[b"GG"]);
        let mut rect = Rect::new(30.0, 0.0, 5.0, 5.0);
        let mut vel_x = -20.0;
        let _hit = resolve_horizontal(&mut rect, &mut vel_x, &level, 1.0);
        assert_eq!(rect.x, TS);
        assert_eq!(vel_x, 0.0);
    }

    #[test]
    fn resolve_horizontal_returns_hit_info_with_side() {
        let level = Level::from_ascii(&[b"GG"]);
        let mut rect = Rect::new(10.0, 0.0, 5.0, 5.0);
        let mut vel_x = 20.0;
        let hit = resolve_horizontal(&mut rect, &mut vel_x, &level, 1.0);
        assert_eq!(hit.side, HitSide::Right);
        assert_eq!(hit.tile_rect, Rect::new(TS, 0.0, TS, TS));
    }

    #[test]
    fn resolve_vertical_no_collision_moves_freely() {
        let level = Level::from_ascii(&[b"...", b"..G"]);
        let mut rect = Rect::new(0.0, 0.0, 5.0, 5.0);
        let mut vel_y = 10.0;
        let mut grounded = false;
        let _hit = resolve_vertical(&mut rect, &mut vel_y, &mut grounded, &level, 1.0);
        assert_eq!(rect.y, 10.0);
        assert_eq!(vel_y, 10.0);
        assert!(!grounded);
    }

    #[test]
    fn resolve_vertical_lands_on_top() {
        let level = tile_below();
        let mut rect = Rect::new(TS * 2.0, 11.0, 5.0, 5.0);
        let mut vel_y = 10.0;
        let mut grounded = false;
        let _hit = resolve_vertical(&mut rect, &mut vel_y, &mut grounded, &level, 1.0);
        assert_eq!(rect.y, TS - 5.0);
        assert_eq!(vel_y, 0.0);
        assert!(grounded);
    }

    #[test]
    fn resolve_vertical_hits_ceiling() {
        let level = Level::from_ascii(&[b"..G", b"..."]);
        let mut rect = Rect::new(TS * 2.0, TS + 10.0, 5.0, 5.0);
        let mut vel_y = -20.0;
        let mut grounded = true;
        let _hit = resolve_vertical(&mut rect, &mut vel_y, &mut grounded, &level, 1.0);
        assert_eq!(vel_y, 0.0);
        assert!(grounded);
        assert_eq!(rect.y, TS);
    }

    #[test]
    fn resolve_vertical_returns_hit_info_with_side() {
        let level = tile_below();
        let mut rect = Rect::new(TS * 2.0, 11.0, 5.0, 5.0);
        let mut vel_y = 10.0;
        let mut grounded = false;
        let hit = resolve_vertical(&mut rect, &mut vel_y, &mut grounded, &level, 1.0);
        assert_eq!(hit.side, HitSide::Top);
    }

    #[test]
    fn level_solid_tile_rects_includes_ground_only() {
        let level = Level::from_ascii(&[
            b".....",
            b".....",
            b"..G..",
            b"..G..",
            b"GGGGG",
        ]);
        let rects = level.solid_tile_rects();
        assert_eq!(rects.len(), 7);
    }
}
