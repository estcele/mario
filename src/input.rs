#[allow(unused_imports)]
use crate::math::Vec2;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Jump,
    Restart,
    Quit,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct KeyState {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub restart: bool,
    pub quit: bool,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub restart_pressed: bool,
    pub quit_pressed: bool,
    prev_jump: bool,
    prev_restart: bool,
    prev_quit: bool,
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_from(&mut self, ks: KeyState) {
        self.left = ks.left;
        self.right = ks.right;
        self.jump_held = ks.jump;
        self.jump_pressed = ks.jump && !self.prev_jump;
        self.restart_pressed = ks.restart && !self.prev_restart;
        self.quit_pressed = ks.quit && !self.prev_quit;
        self.prev_jump = ks.jump;
        self.prev_restart = ks.restart;
        self.prev_quit = ks.quit;
    }
}

#[cfg(not(test))]
pub fn poll_input(input: &mut Input) {
    use macroquad::input::{is_key_down, is_key_pressed};
    let ks = KeyState {
        left: is_key_down(macroquad::input::KeyCode::A)
            || is_key_down(macroquad::input::KeyCode::Left),
        right: is_key_down(macroquad::input::KeyCode::D)
            || is_key_down(macroquad::input::KeyCode::Right),
        jump: is_key_down(macroquad::input::KeyCode::Space)
            || is_key_down(macroquad::input::KeyCode::W)
            || is_key_down(macroquad::input::KeyCode::Up),
        restart: is_key_pressed(macroquad::input::KeyCode::R),
        quit: is_key_pressed(macroquad::input::KeyCode::Escape),
    };
    input.update_from(ks);
}

#[cfg(test)]
pub fn poll_input(_input: &mut Input) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn ks(left: bool, right: bool, jump: bool, restart: bool, quit: bool) -> KeyState {
        KeyState {
            left,
            right,
            jump,
            restart,
            quit,
        }
    }

    #[test]
    fn new_input_has_no_edges_pressed() {
        let input = Input::new();
        assert!(!input.jump_pressed);
        assert!(!input.restart_pressed);
        assert!(!input.quit_pressed);
        assert!(!input.left);
        assert!(!input.right);
        assert!(!input.jump_held);
    }

    #[test]
    fn held_left_sets_left() {
        let mut input = Input::new();
        input.update_from(ks(true, false, false, false, false));
        assert!(input.left);
        assert!(!input.right);
    }

    #[test]
    fn held_right_sets_right() {
        let mut input = Input::new();
        input.update_from(ks(false, true, false, false, false));
        assert!(input.right);
        assert!(!input.left);
    }

    #[test]
    fn held_jump_sets_jump_held_but_not_pressed_on_second_tick() {
        let mut input = Input::new();
        input.update_from(ks(false, false, true, false, false));
        assert!(input.jump_held);
        assert!(input.jump_pressed);

        input.update_from(ks(false, false, true, false, false));
        assert!(input.jump_held);
        assert!(!input.jump_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.jump_held);
        assert!(!input.jump_pressed);

        input.update_from(ks(false, false, true, false, false));
        assert!(input.jump_held);
        assert!(input.jump_pressed);
    }

    #[test]
    fn restart_edge_fires_only_on_first_tick() {
        let mut input = Input::new();
        input.update_from(ks(false, false, false, true, false));
        assert!(input.restart_pressed);

        input.update_from(ks(false, false, false, true, false));
        assert!(!input.restart_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.restart_pressed);

        input.update_from(ks(false, false, false, true, false));
        assert!(input.restart_pressed);
    }

    #[test]
    fn quit_edge_fires_only_on_first_tick() {
        let mut input = Input::new();
        input.update_from(ks(false, false, false, false, true));
        assert!(input.quit_pressed);

        input.update_from(ks(false, false, false, false, true));
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, true));
        assert!(input.quit_pressed);
    }

    #[test]
    fn multiple_keys_independent() {
        let mut input = Input::new();
        input.update_from(ks(true, false, true, false, false));
        assert!(input.left);
        assert!(!input.right);
        assert!(input.jump_held);
        assert!(input.jump_pressed);
        assert!(!input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(true, false, true, false, false));
        assert!(input.left);
        assert!(input.jump_held);
        assert!(!input.jump_pressed);
    }

    #[test]
    fn release_jump_clears_prev_state() {
        let mut input = Input::new();
        input.update_from(ks(false, false, true, false, false));
        assert!(input.jump_held);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.jump_held);
        assert!(!input.jump_pressed);

        input.update_from(ks(false, false, true, false, false));
        assert!(input.jump_held);
        assert!(input.jump_pressed);
    }

    #[test]
    fn restart_and_quit_independent() {
        let mut input = Input::new();
        input.update_from(ks(false, false, false, true, false));
        assert!(input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, true, false));
        assert!(input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, true));
        assert!(!input.restart_pressed);
        assert!(input.quit_pressed);

        input.update_from(ks(false, false, false, false, false));
        assert!(!input.restart_pressed);
        assert!(!input.quit_pressed);

        input.update_from(ks(false, false, false, false, true));
        assert!(!input.restart_pressed);
        assert!(input.quit_pressed);
    }
}