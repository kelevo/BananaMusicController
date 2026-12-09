# Spec Delta

## MODIFIED Requirements

### Requirement: Platform-specific settings controls
The settings window SHALL display only the options applicable to the active operating system using the minimalist `#0F0F0F` brand design and apply changes immediately to the player window.

#### Scenario: Settings options shown on macOS
- **WHEN** the settings window is opened on macOS
- **THEN** it SHALL display the brand logo, Normal/Mini player mode switch, Dark/Liquidglass style switch, and Kelevo Estudio footer
- **AND** Windows-only options (taskbar side and monitor selector) SHALL NOT be displayed

#### Scenario: Settings options shown on Windows
- **WHEN** the settings window is opened on Windows
- **THEN** it SHALL display the complete white Banana Music Controller logo aligned top-left followed by 3 segmented switches (`Modo del reproductor`: `"Reproductor normal"` / `"En barra de tareas"`, `Estilo`: `"Normal"` / `"Acrilica"`, `Posición en la barra de tareas`: `"Izquierda"` / `"Derecha"`) and the `Monitor` selector
- **AND** the `Estilo` switch SHALL only be interactive when `"Reproductor normal"` is active, displaying a clear explanatory note when in taskbar mode

### Requirement: Author credits in settings window
The settings window SHALL display the official Kelevo Estudio logo (`LogoMinusOneKelevo.svg`) anchored in the bottom-right corner on both macOS and Windows.

#### Scenario: Credits visible in settings window
- **WHEN** the user opens the settings window on macOS or Windows
- **THEN** the Kelevo Estudio logo SHALL be clearly visible in the bottom-right corner of the window

### Requirement: Persistent user preferences across restarts
The system SHALL persist the user's player mode, visual style (`macosStyle` and `windowsStyle`), Windows taskbar side, and selected monitor identifier to local storage and restore them automatically on application startup.

#### Scenario: Preferences survive app restart
- **WHEN** the user changes the player mode, Windows style (`normal` / `acrylic`), or embedded position and restarts Banana Music Controller
- **THEN** the application SHALL launch directly in the saved mode, style, and position
