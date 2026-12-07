# macos-dock-mini-player Specification

## Purpose

Permitir en macOS un modo de mini reproductor compacto cuya altura se adapta automáticamente al tamaño actual del Dock del sistema, eliminando la barra de progreso y conservando únicamente la carátula animada, la información de la pista y los controles esenciales de reproducción.

## Requirements

### Requirement: macOS Dock height detection for mini player
When the mini player mode is active on macOS, the system SHALL query the current macOS Dock height and resize the player window height to match it within safe minimum and maximum bounds.

#### Scenario: Dock visible at bottom with custom size
- **WHEN** the user activates mini player mode on macOS with the Dock visible at the bottom of the screen
- **THEN** the player window height SHALL adjust to match the measured Dock height and scale its internal layout proportionally

#### Scenario: Dock hidden or positioned on the side
- **WHEN** the user activates mini player mode on macOS while Dock auto-hide is enabled or the Dock is placed on the left or right edge
- **THEN** the system SHALL derive the height from the configured Dock tile size preference (with a safe fallback height if unavailable) so the mini player remains legible and usable

### Requirement: Mini player layout without progress bar
In macOS mini player mode, the widget SHALL omit the progress bar and time counters while preserving the circular artwork with its reactive audio spectrum animation, the song title and artist, and the Previous, Play/Pause, and Next controls.

#### Scenario: Active playback in macOS mini player mode
- **WHEN** media is playing in macOS mini player mode
- **THEN** the widget SHALL display the animated circular artwork, the track title and artist, and functional Previous, Play/Pause, and Next buttons
- **AND** the progress bar and elapsed/total time labels SHALL NOT be rendered

#### Scenario: Switching back to normal mode
- **WHEN** the user switches from mini player mode back to normal mode on macOS
- **THEN** the widget SHALL restore its standard dimensions and render the progress bar again
