use crate::math::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Ground,
    Brick,
    Question,
    Pipe,
}

pub const TILE_SIZE: i32 = 16;
pub const KILL_Y: i32 = 16 * 16;

#[derive(Clone, Debug)]
pub struct Level {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
}

impl Level {
    pub fn from_ascii(grid: &[&[u8]]) -> Self {
        if grid.is_empty() {
            return Level {
                width: 0,
                height: 0,
                tiles: vec![],
            };
        }
        let height = grid.len() as u32;
        let width = grid[0].len() as u32;
        for row in grid {
            if row.len() as u32 != width {
                return Level {
                    width: 0,
                    height: 0,
                    tiles: vec![],
                };
            }
        }
        let mut tiles = Vec::with_capacity((width * height) as usize);
        for row in grid {
            for &b in *row {
                let t = match b {
                    b'.' => Tile::Empty,
                    b'G' => Tile::Ground,
                    b'B' => Tile::Brick,
                    b'?' => Tile::Question,
                    b'P' => Tile::Pipe,
                    _ => Tile::Empty,
                };
                tiles.push(t);
            }
        }
        Level {
            width,
            height,
            tiles,
        }
    }

    pub fn tile_at(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 {
            return Tile::Empty;
        }
        let c = col as u32;
        let r = row as u32;
        if c >= self.width || r >= self.height {
            return Tile::Empty;
        }
        self.tiles[r as usize * self.width as usize + c as usize]
    }

    pub fn is_solid_at(&self, col: i32, row: i32) -> bool {
        !matches!(self.tile_at(col, row), Tile::Empty)
    }

    pub fn set_tile_at(&mut self, col: i32, row: i32, t: Tile) {
        if col < 0 || row < 0 || (col as u32) >= self.width || (row as u32) >= self.height { return; }
        let idx = (row as u32 * self.width + col as u32) as usize;
        self.tiles[idx] = t;
    }

    pub fn world_width_px(&self) -> i32 {
        self.width as i32 * TILE_SIZE
    }

    pub fn spawn_rects(&self) -> Vec<Rect> {
        let mut rects = Vec::new();
        for row in 0..self.height as i32 {
            for col in 0..self.width as i32 {
                if self.is_solid_at(col, row) {
                    rects.push(Rect::new(
                        col as f32 * TILE_SIZE as f32,
                        row as f32 * TILE_SIZE as f32,
                        TILE_SIZE as f32,
                        TILE_SIZE as f32,
                    ));
                }
            }
        }
        rects
    }

    pub fn solid_tile_rects(&self) -> Vec<Rect> {
        let mut out = Vec::new();
        for row in 0..self.height as i32 {
            for col in 0..self.width as i32 {
                if self.is_solid_at(col, row) {
                    out.push(Rect::new(
                        (col * TILE_SIZE) as f32,
                        (row * TILE_SIZE) as f32,
                        TILE_SIZE as f32,
                        TILE_SIZE as f32,
                    ));
                }
            }
        }
        out
    }
}

pub fn fixture_level() -> Level {
    Level::from_ascii(&[
        b".....",
        b".....",
        b"..G..",
        b"..G..",
        b"GGGGG",
    ])
}

pub const STARTING_AREA: &[&[u8]] = &[
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b".................B......................................................................................................................................................................................",
b"................???...BBB.P.......................P.............................P.......................................................................................................................",
b"..........................P.......................P.............................P.......................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"........................................................................................................................................................................................................",
b"GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
b"GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
];


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_ascii_parses_each_tile_char() {
        let grid: &[&[u8]] = &[b".GB?P"];
        let level = Level::from_ascii(grid);
        assert_eq!(level.tile_at(0, 0), Tile::Empty);
        assert_eq!(level.tile_at(1, 0), Tile::Ground);
        assert_eq!(level.tile_at(2, 0), Tile::Brick);
        assert_eq!(level.tile_at(3, 0), Tile::Question);
        assert_eq!(level.tile_at(4, 0), Tile::Pipe);
    }

    #[test]
    fn from_ascii_returns_empty_for_unknown_char() {
        let grid: &[&[u8]] = &[b"X"];
        let level = Level::from_ascii(grid);
        assert_eq!(level.tile_at(0, 0), Tile::Empty);
    }

    #[test]
    fn from_ascii_rejects_irregular_grid() {
        let grid: &[&[u8]] = &[b"...", b"...."];
        let level = Level::from_ascii(grid);
        assert_eq!(level.width, 0);
        assert_eq!(level.height, 0);
        assert!(level.tiles.is_empty());
    }

    #[test]
    fn tile_at_returns_empty_for_negative_col() {
        let level = Level::from_ascii(&[b"G"]);
        assert_eq!(level.tile_at(-1, 0), Tile::Empty);
    }

    #[test]
    fn tile_at_returns_empty_for_negative_row() {
        let level = Level::from_ascii(&[b"G"]);
        assert_eq!(level.tile_at(0, -1), Tile::Empty);
    }

    #[test]
    fn tile_at_returns_empty_for_col_beyond_width() {
        let level = Level::from_ascii(&[b"G"]);
        assert_eq!(level.tile_at(5, 0), Tile::Empty);
    }

    #[test]
    fn tile_at_returns_empty_for_row_beyond_height() {
        let level = Level::from_ascii(&[b"G"]);
        assert_eq!(level.tile_at(0, 5), Tile::Empty);
    }

    #[test]
    fn is_solid_at_true_for_ground() {
        let level = Level::from_ascii(&[b"G"]);
        assert!(level.is_solid_at(0, 0));
    }

    #[test]
    fn is_solid_at_true_for_brick() {
        let level = Level::from_ascii(&[b"B"]);
        assert!(level.is_solid_at(0, 0));
    }

    #[test]
    fn is_solid_at_true_for_question() {
        let level = Level::from_ascii(&[b"?"]);
        assert!(level.is_solid_at(0, 0));
    }

    #[test]
    fn is_solid_at_true_for_pipe() {
        let level = Level::from_ascii(&[b"P"]);
        assert!(level.is_solid_at(0, 0));
    }

    #[test]
    fn is_solid_at_false_for_empty() {
        let level = Level::from_ascii(&[b"."]);
        assert!(!level.is_solid_at(0, 0));
    }

    #[test]
    fn world_width_px_equals_width_times_tile_size() {
        let level = Level::from_ascii(&[b".........."]);
        assert_eq!(level.world_width_px(), 10 * 16);
    }

    #[test]
    fn start_area_has_expected_dimensions() {
        let level = Level::from_ascii(STARTING_AREA);
        assert_eq!(level.width, 200);
        assert_eq!(level.height, 14);
    }

    #[test]
    fn start_area_has_ground_in_bottom_rows() {
        let level = Level::from_ascii(STARTING_AREA);
        for col in 0..200 {
            assert_eq!(level.tile_at(col, 12), Tile::Ground);
            assert_eq!(level.tile_at(col, 13), Tile::Ground);
        }
    }

    #[test]
    fn start_area_question_blocks_at_expected_columns() {
        let level = Level::from_ascii(STARTING_AREA);
        assert_eq!(level.tile_at(16, 4), Tile::Question);
        assert_eq!(level.tile_at(17, 4), Tile::Question);
        assert_eq!(level.tile_at(18, 4), Tile::Question);
    }

    #[test]
    fn start_area_pipes_at_expected_columns() {
        let level = Level::from_ascii(STARTING_AREA);
        for row in 4..=5 {
            assert_eq!(level.tile_at(26, row), Tile::Pipe);
            assert_eq!(level.tile_at(50, row), Tile::Pipe);
            assert_eq!(level.tile_at(80, row), Tile::Pipe);
        }
    }

    #[test]
    fn set_tile_at_mutates_existing_tile() {
        let mut level = Level::from_ascii(&[b"G"]);
        assert_eq!(level.tile_at(0, 0), Tile::Ground);
        level.set_tile_at(0, 0, Tile::Brick);
        assert_eq!(level.tile_at(0, 0), Tile::Brick);
    }

    #[test]
    fn set_tile_at_out_of_bounds_is_noop() {
        let mut level = Level::from_ascii(&[b"G"]);
        level.set_tile_at(-1, 0, Tile::Brick);
        level.set_tile_at(0, -1, Tile::Brick);
        level.set_tile_at(5, 0, Tile::Brick);
        level.set_tile_at(0, 5, Tile::Brick);
        assert_eq!(level.tile_at(0, 0), Tile::Ground);
    }
}