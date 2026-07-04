# enemy-goomba Specification

## Purpose
TBD - created by archiving change super-mario-mvp-demo. Update Purpose after archive.
## Requirements
### Requirement: Goomba patrols left and right
The system SHALL spawn Goombas that walk at constant speed in their initial facing direction and reverse direction upon hitting a wall or a step edge.

#### Scenario: Walks until wall
- **WHEN** a Goomba's horizontal motion would overlap a solid tile
- **THEN** the Goomba SHALL reverse direction and continue walking

#### Scenario: Reverses at ledge
- **WHEN** the tile immediately ahead in the walking direction is empty (cliff)
- **THEN** the Goomba SHALL reverse direction before stepping off

### Requirement: Goomba dies when stomped
The system SHALL destroy a Goomba when Mario's AABB overlaps its top quarter while Mario is moving downward.

#### Scenario: Stomp kills Goomba
- **WHEN** Mario's bottom AABB overlaps the top portion of a Goomba AND Mario's vertical velocity is positive
- **THEN** the Goomba SHALL be removed from the world, score SHALL increase by 100, and a stomp sound SHALL play

### Requirement: Goomba damages Mario on side contact
The system SHALL damage Mario when Mario's AABB overlaps a Goomba outside the stomp region while Mario is alive.

#### Scenario: Side contact kills Mario
- **WHEN** Mario's AABB overlaps a Goomba outside its top quarter and Mario is not invulnerable
- **THEN** Mario SHALL enter the Dead state and lose one life

