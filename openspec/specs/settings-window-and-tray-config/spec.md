# settings-window-and-tray-config Specification

## Purpose

Proveer acceso a una ventana de configuración desde el icono de la barra de menús en macOS y el System Tray en Windows para alternar modos de reproductor y ajustar opciones específicas de cada sistema operativo, con persistencia local y créditos de autoría.

## Requirements

### Requirement: Tray menu entry to open settings window
The system SHALL expose a `"Configuración"` option in the tray/menu bar icon menu on both macOS and Windows that opens or focuses the settings window.

#### Scenario: Opening settings on macOS from Menu Bar icon
- **WHEN** the user right-clicks the Banana Music Controller icon in the macOS Menu Bar and selects `"Configuración"`
- **THEN** the settings window SHALL open (or come to focus if already open)

#### Scenario: Opening settings on Windows from System Tray icon
- **WHEN** the user accesses the Banana Music Controller icon in the Windows System Tray and selects `"Configuración"`
- **THEN** the settings window SHALL open (or come to focus if already open)

### Requirement: Platform-specific settings controls
The settings window SHALL display only the options applicable to the active operating system and apply changes immediately to the player window.

#### Scenario: Settings options shown on macOS
- **WHEN** the settings window is opened on macOS
- **THEN** it SHALL allow toggling only between Normal Player mode and Mini Player mode
- **AND** Windows-only options (taskbar side and monitor selector) SHALL NOT be displayed

#### Scenario: Settings options shown on Windows
- **WHEN** the settings window is opened on Windows
- **THEN** it SHALL allow toggling between Floating (Normal) mode and Embedded Taskbar mode
- **AND** it SHALL allow selecting the taskbar side (Left or Right) and the target monitor from the list of currently connected displays

### Requirement: Author credits in settings window
The settings window SHALL display the exact credit text `"Creado con amor por Patrick J. Hernandez"` anchored in the bottom-right corner on both macOS and Windows.

#### Scenario: Credits visible in settings window
- **WHEN** the user opens the settings window on macOS or Windows
- **THEN** the text `"Creado con amor por Patrick J. Hernandez"` SHALL be clearly visible in the bottom-right corner of the window

### Requirement: Persistent user preferences across restarts
The system SHALL persist the user's player mode, Windows taskbar side, and selected monitor identifier to local storage and restore them automatically on application startup.

#### Scenario: Preferences survive app restart
- **WHEN** the user changes the player mode or embedded position and restarts Banana Music Controller
- **THEN** the application SHALL launch directly in the saved mode and position
