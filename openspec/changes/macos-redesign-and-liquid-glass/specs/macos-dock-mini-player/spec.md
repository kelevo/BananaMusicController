## REMOVED Requirements

### Requirement: macOS Dock height detection for mini player
**Reason**: El usuario decidió dejar de adaptar dinámicamente el mini reproductor al tamaño del Dock de macOS y usar en su lugar una altura fija ligeramente menor (~10% menos alto) para lograr una apariencia consistente en estilos `Dark` y `Liquidglass`.
**Migration**: Reemplazado por el requisito `Fixed compact height for macOS mini player` con altura fija de 52 px lógicos.

## ADDED Requirements

### Requirement: Fixed compact height for macOS mini player
When the mini player mode is active on macOS, the system SHALL resize the player window to a fixed compact height of 52 logical pixels (approximately 10% shorter than the previous default) regardless of Dock size or auto-hide state, scaling its internal layout proportionally in both `Dark` and `Liquidglass` styles.

#### Scenario: Activating mini player mode on macOS
- **WHEN** the user activates mini player mode on macOS
- **THEN** the player window SHALL resize to the fixed compact height of 52 logical pixels and scale the circular artwork, spectrum, text, and controls proportionally

#### Scenario: Mini player preserves fixed height across styles
- **WHEN** the user switches between `Dark` and `Liquidglass` while in macOS mini player mode
- **THEN** the player window SHALL keep the fixed 52-pixel compact height without rendering the progress bar
