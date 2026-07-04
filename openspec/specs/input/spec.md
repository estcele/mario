# input Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Keyboard input mapping
The system SHALL map keyboard input to logical actions: MoveLeft (A or LeftArrow), MoveRight (D or RightArrow), Jump (Space, W or UpArrow), Restart (R), Quit (Escape).

#### Scenario: Pressing left moves Mario left
- **WHEN** the user presses A or LeftArrow
- **THEN** `Input::left` SHALL be true for the next logical tick

#### Scenario: Pressing jump triggers a jump
- **WHEN** the user presses Space, W or UpArrow while grounded
- **THEN** `Input::jump_pressed` SHALL be true for the logical tick in which it transitioned

### Requirement: One-shot edge detection
The system SHALL distinguish held buttons from freshly pressed edges so that jump and restart fire exactly once per physical keypress.

#### Scenario: Jump does not repeat while held
- **WHEN** the user holds the jump key down
- **THEN** only the first tick after the transition SHALL report `jump_pressed = true`; subsequent ticks SHALL report false until the key is released and pressed again

