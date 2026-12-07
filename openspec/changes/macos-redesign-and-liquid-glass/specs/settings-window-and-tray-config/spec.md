## MODIFIED Requirements

### Requirement: Platform-specific settings controls
The settings window SHALL display only the options applicable to the active operating system and apply changes immediately to the player window.

#### Scenario: Settings options shown on macOS
- **WHEN** the settings window is opened on macOS
- **THEN** it SHALL render with a `#0F0F0F` minimalist background, the white Banana Music Controller logo at the top, a player mode selector (`Reproductor normal` | `Reproductor mini`), and a style selector (`Dark` | `Liquidglass`)
- **AND** Windows-only options (taskbar side and monitor selector) SHALL NOT be displayed

#### Scenario: Settings options shown on Windows
- **WHEN** the settings window is opened on Windows
- **THEN** it SHALL allow toggling between Floating (Normal) mode and Embedded Taskbar mode
- **AND** it SHALL allow selecting the taskbar side (Left or Right) and the target monitor from the list of currently connected displays

### Requirement: Author credits in settings window
The settings window SHALL display author branding anchored in the bottom-right corner: the Kelevo Estudio logo on macOS, and the exact credit text `"Creado con amor por Patrick J. Hernandez"` on Windows.

#### Scenario: Credits visible in settings window
- **WHEN** the user opens the settings window on macOS
- **THEN** the Kelevo Estudio logo (`LogoMinusOneKelevo.svg`) SHALL be clearly visible in the bottom-right corner of the window

#### Scenario: Credits visible in Windows settings window
- **WHEN** the user opens the settings window on Windows
- **THEN** the text `"Creado con amor por Patrick J. Hernandez"` SHALL be clearly visible in the bottom-right corner of the window

### Requirement: Persistent user preferences across restarts
The system SHALL persist the user's player mode, macOS visual style (`dark` or `liquidglass`), Windows taskbar side, and selected monitor identifier to local storage and restore them automatically on application startup.

#### Scenario: Preferences survive app restart
- **WHEN** the user changes the player mode, macOS visual style, or Windows embedded position and restarts Banana Music Controller
- **THEN** the application SHALL launch directly with the saved mode, visual style, and position
