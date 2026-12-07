# windows-taskbar-embedded-player Specification

## Purpose

Permitir en Windows un modo de reproductor embebido en la barra de tareas con ubicación dinámica (izquierda o derecha) y selección de monitor, eliminando la barra de progreso mientras conserva la carátula animada, el título e intérprete y los botones de control.

## Requirements

### Requirement: Embedded taskbar mode positioning on Windows
When embedded taskbar mode is active on Windows, the system SHALL position and size the player window to align cleanly inside the taskbar region of the selected monitor on either the left or right side.

#### Scenario: Embedded player anchored on the left side of the chosen monitor
- **WHEN** the user enables embedded mode on Windows and selects the left side on a specific monitor
- **THEN** the player window SHALL match the taskbar height of that monitor and anchor on the left side of its taskbar area

#### Scenario: Embedded player anchored on the right side of the chosen monitor
- **WHEN** the user enables embedded mode on Windows and selects the right side on a specific monitor
- **THEN** the player window SHALL match the taskbar height of that monitor and anchor on the right side of its taskbar area without overlapping the system tray clock area

#### Scenario: Selected monitor is disconnected
- **WHEN** the previously configured monitor is no longer available on Windows
- **THEN** the system SHALL fall back gracefully to the primary monitor taskbar without crashing

### Requirement: Embedded player layout without progress bar and locked dragging
In Windows embedded taskbar mode, the widget SHALL hide the progress bar, preserve the animated circular artwork, track title, artist, and Previous/Play-Pause/Next controls, and disable free window dragging.

#### Scenario: Active playback in Windows embedded mode
- **WHEN** media is playing while embedded taskbar mode is active on Windows
- **THEN** the widget SHALL display the animated circular artwork, track title, artist, and playback controls without rendering the progress bar
- **AND** dragging the widget with the mouse SHALL NOT detach it from the taskbar

#### Scenario: Switching back to floating mode
- **WHEN** the user switches from embedded mode back to floating (normal) mode on Windows
- **THEN** the widget SHALL restore its standard floating dimensions, progress bar, and free dragging behavior
