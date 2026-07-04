#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn intersects(self, other: Rect) -> bool {
        self.x <= other.x + other.w
            && self.x + self.w >= other.x
            && self.y <= other.y + other.h
            && self.y + self.h >= other.y
    }

    pub fn translated_by(self, v: Vec2) -> Rect {
        Rect::new(self.x + v.x, self.y + v.y, self.w, self.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_zero_returns_zero() {
        let v = Vec2::zero();
        assert_eq!(v, Vec2 { x: 0.0, y: 0.0 });
    }

    #[test]
    fn vec2_length_of_unit_axes() {
        assert!((Vec2::new(1.0, 0.0).length() - 1.0).abs() < 1e-6);
        assert!((Vec2::new(0.0, 1.0).length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn rect_translated_by_adds_components() {
        let r = Rect::new(1.0, 2.0, 3.0, 4.0);
        let moved = r.translated_by(Vec2::new(5.0, -1.0));
        assert_eq!(moved, Rect::new(6.0, 1.0, 3.0, 4.0));
    }

    #[test]
    fn rect_intersects_when_overlapping() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(5.0, 5.0, 10.0, 10.0);
        assert!(a.intersects(b));
    }

    #[test]
    fn rect_does_not_intersect_when_disjoint() {
        let a = Rect::new(0.0, 0.0, 5.0, 5.0);
        let b = Rect::new(10.0, 10.0, 5.0, 5.0);
        assert!(!a.intersects(b));
    }

    #[test]
    fn rect_intersects_when_edge_touching() {
        let a = Rect::new(0.0, 0.0, 5.0, 5.0);
        let b = Rect::new(5.0, 0.0, 5.0, 5.0);
        assert!(a.intersects(b));
    }

    #[test]
    fn rect_does_not_intersect_when_only_separated_axis() {
        let a = Rect::new(0.0, 0.0, 5.0, 5.0);
        let b = Rect::new(20.0, 0.0, 5.0, 5.0);
        assert!(!a.intersects(b));
    }
}