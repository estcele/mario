# tile-interaction Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Question block produces a coin when hit from below
The system SHALL convert a question block into a normal brick and spawn an animated coin when Mario's head collides with the bottom of the block from below, only once per block.

#### Scenario: First hit spawns coin
- **WHEN** Mario's vertical motion collides with the bottom of a question block
- **THEN** the block SHALL change to brick, a coin SHALL pop up and be collected, and score SHALL increase by 200

#### Scenario: Subsequent hits do nothing
- **WHEN** Mario hits a block that has already been activated
- **THEN** no coin SHALL spawn and the block SHALL remain as brick

### Requirement: Brick block breaks when hit from below
The system SHALL allow small Mario to break a brick block by hitting it from below with an upward motion; otherwise the brick SHALL be solid (acts as ceiling).

#### Scenario: Brick breaks on hit
- **WHEN** Mario collides with the bottom of a brick block from below
- **THEN** the brick SHALL be removed from the world and a break sound SHALL play

#### Scenario: Brick blocks upward motion when solid
- **WHEN** Mario's upward motion collides with the bottom of a solid block
- **THEN** Mario SHALL be placed below the block and vertical velocity zeroed

