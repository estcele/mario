# game-loop Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Game main loop runs at fixed time step
The system SHALL run a main game loop with a fixed logical time step of 1/60 seconds (dt = 1.0/60.0) and render once per OS frame, while advancing all entity updates by whole logical steps per accumulated frame time.

#### Scenario: Frame accumulator advances multiple steps
- **WHEN** the OS reports a frame delta greater than 1/60 seconds
- **THEN** the loop SHALL run whole logical ticks (dt each) until accumulated time is below one tick, then render once

#### Scenario: Quit on Escape
- **WHEN** the user presses the Escape key
- **THEN** the game SHALL exit the main loop and terminate the process

### Requirement: Window uses nearest-neighbour scaling
The system SHALL configure the rendering context to scale the internal pixel canvas to the window with FilterMode::Nearest so that pixels remain sharp at any zoom level.

#### Scenario: Pixel-perfect upscaling
- **WHEN** the window is resized to a non-integer multiple of the internal canvas size
- **THEN** the rendering SHALL use integer scaling and clamp to the largest integer scale that fits the window

