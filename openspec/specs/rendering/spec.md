# rendering Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Internal pixel canvas at low resolution
The system SHALL maintain an internal render canvas of 320x180 pixels and draw all game content into it before scaling to the window.

#### Scenario: All gameplay drawn into internal canvas
- **WHEN** the main loop calls render
- **THEN** tiles, entities and HUD SHALL be drawn into the 320x180 internal canvas using integer pixel coordinates

### Requirement: Camera follows Mario horizontally
The system SHALL position the camera so that Mario is horizontally near the horizontal centre of the canvas while staying within the level bounds, and vertically fixed at ground level.

#### Scenario: Mario centred when far from edges
- **WHEN** Mario's world x is greater than the camera's left bound and less than the right bound of the level
- **THEN** the camera x SHALL equal (Mario.x - canvas_width/2)

#### Scenario: Camera clamped at level edges
- **WHEN** Mario would be drawn outside the level bounds
- **THEN** the camera SHALL clamp so the level edge aligns with the canvas edge

### Requirement: Tiles drawn from a sprite sheet
The system SHALL draw each tile type (ground, brick, question, pipe) from a single tile sprite sheet using the tile's source rectangle.

#### Scenario: Tile renders correct sprite
- **WHEN** a tile of type "question" exists at grid position (x, y)
- **THEN** the renderer SHALL draw the question-mark sprite from the tile sheet at world position (x * TILE_SIZE, y * TILE_SIZE)

