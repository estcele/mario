pub const GRAVITY: f32 = 1500.0;
pub const MAX_FALL_SPEED: f32 = 600.0;
pub const MOVE_ACCEL: f32 = 1200.0;
pub const MAX_RUN_SPEED: f32 = 180.0;
pub const FRICTION: f32 = 1500.0;
pub const JUMP_VELOCITY: f32 = -480.0;
pub const JUMP_CUT_THRESHOLD: f32 = 240.0;

pub fn apply_gravity(vel_y: &mut f32, dt: f32) {
    *vel_y += GRAVITY * dt;
}
pub fn clamp_fall_speed(vel_y: &mut f32) {
    if *vel_y > MAX_FALL_SPEED {
        *vel_y = MAX_FALL_SPEED;
    }
}
pub fn apply_friction(vel_x: &mut f32, dt: f32) {
    if *vel_x > 0.0 {
        *vel_x = (*vel_x - FRICTION * dt).max(0.0);
    } else if *vel_x < 0.0 {
        *vel_x = (*vel_x + FRICTION * dt).min(0.0);
    }
}
pub fn apply_acceleration(vel_x: &mut f32, dir: i8, dt: f32) {
    if dir != 0 {
        *vel_x += dir as f32 * MOVE_ACCEL * dt;
        *vel_x = vel_x.clamp(-MAX_RUN_SPEED, MAX_RUN_SPEED);
    }
}
pub fn cut_jump_if_button_released(vel_y: &mut f32, jump_held: bool) {
    if !jump_held && *vel_y < 0.0 && *vel_y > -JUMP_CUT_THRESHOLD {
        *vel_y = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn gravity_increases_vel_y() {
        let mut vy = 0.0;
        apply_gravity(&mut vy, 1.0 / 60.0);
        assert!(approx_eq(vy, GRAVITY / 60.0));
    }

    #[test]
    fn gravity_zero_dt_no_change() {
        let mut vy = 123.4;
        apply_gravity(&mut vy, 0.0);
        assert!(approx_eq(vy, 123.4));
    }

    #[test]
    fn clamp_fall_speed_caps_at_max() {
        let mut vy = 1000.0;
        clamp_fall_speed(&mut vy);
        assert!(approx_eq(vy, MAX_FALL_SPEED));
    }

    #[test]
    fn clamp_does_nothing_below_max() {
        let mut vy = 250.0;
        clamp_fall_speed(&mut vy);
        assert!(approx_eq(vy, 250.0));
    }

    #[test]
    fn friction_zeroes_positive_vel() {
        let mut vx = 180.0;
        apply_friction(&mut vx, 1.0);
        assert!(vx <= 0.0);
        assert!(approx_eq(vx, 0.0));
    }

    #[test]
    fn friction_zeroes_negative_vel() {
        let mut vx = -180.0;
        apply_friction(&mut vx, 1.0);
        assert!(vx >= 0.0);
        assert!(approx_eq(vx, 0.0));
    }

    #[test]
    fn friction_does_not_overshoot_zero() {
        let mut vx = 10.0;
        apply_friction(&mut vx, 0.05);
        assert!(vx >= 0.0);
    }

    #[test]
    fn accel_positive_dir_increases_vel() {
        let mut vx = 0.0;
        apply_acceleration(&mut vx, 1, 1.0 / 60.0);
        assert!(approx_eq(vx, MOVE_ACCEL / 60.0));
    }

    #[test]
    fn accel_negative_dir_decreases_vel() {
        let mut vx = 0.0;
        apply_acceleration(&mut vx, -1, 1.0 / 60.0);
        assert!(approx_eq(vx, -MOVE_ACCEL / 60.0));
    }

    #[test]
    fn accel_dir_zero_does_nothing() {
        let mut vx = 50.0;
        apply_acceleration(&mut vx, 0, 0.5);
        assert!(approx_eq(vx, 50.0));
    }

    #[test]
    fn accel_clamps_to_max_run_speed() {
        let mut vx = 100.0;
        apply_acceleration(&mut vx, 1, 1.0);
        assert!(approx_eq(vx, MAX_RUN_SPEED));

        let mut vx2 = -100.0;
        apply_acceleration(&mut vx2, -1, 1.0);
        assert!(approx_eq(vx2, -MAX_RUN_SPEED));
    }

    #[test]
    fn cut_jump_clears_small_upward_vel() {
        let mut vy = -100.0;
        cut_jump_if_button_released(&mut vy, false);
        assert!(approx_eq(vy, 0.0));
    }

    #[test]
    fn cut_jump_does_nothing_when_held() {
        let mut vy = -100.0;
        cut_jump_if_button_released(&mut vy, true);
        assert!(approx_eq(vy, -100.0));
    }

    #[test]
    fn cut_jump_does_nothing_above_threshold() {
        let mut vy = -300.0;
        cut_jump_if_button_released(&mut vy, false);
        assert!(approx_eq(vy, -300.0));
    }

    #[test]
    fn cut_jump_does_nothing_when_descending() {
        let mut vy = 100.0;
        cut_jump_if_button_released(&mut vy, false);
        assert!(approx_eq(vy, 100.0));
    }
}
