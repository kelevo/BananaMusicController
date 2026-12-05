# Spec Delta

## Purpose

Garantizar que el modo mini reproductor embebido en Windows 11/10 se posicione, dimensione y mantenga visible dentro de los límites reales de la barra de tareas sin importar si el usuario la ubica en la parte superior o inferior ni si utiliza tamaño pequeño, estándar o grande.

## ADDED Requirements

### Requirement: Taskbar edge and size detection across monitors on Windows
When Windows embedded taskbar mode is active, the system SHALL detect the actual taskbar edge (top or bottom) and physical bounds of the selected monitor rather than assuming a bottom-aligned 48px taskbar.

#### Scenario: Taskbar positioned at the top of the screen
- **WHEN** the user configures the Windows 11 taskbar at the top of the screen and activates embedded mode
- **THEN** the player window SHALL position itself vertically inside the top taskbar band instead of anchoring at the bottom of the monitor

#### Scenario: Small taskbar height configured in Windows 11
- **WHEN** the user selects the small taskbar size in Windows 11 settings (~32–40 logical px)
- **THEN** the player window height SHALL fit strictly inside the taskbar height without overflowing onto adjacent application titlebars

#### Scenario: Taskbar positioned at the bottom or on a secondary monitor
- **WHEN** the taskbar is at the bottom edge or the user selects a secondary monitor
- **THEN** the player window SHALL align inside the taskbar bounds of that monitor and fall back to the primary monitor if the selected monitor is disconnected

### Requirement: Embedded horizontal alignment beside the Windows System Tray
When anchored on the right side in Windows embedded mode, the system SHALL position the player immediately to the left of the system tray notification area without overlapping tray icons, language indicator, or clock.

#### Scenario: Right-side anchor beside the notification area
- **WHEN** embedded mode is configured on the right side of the primary monitor
- **THEN** the player SHALL sit cleanly to the left of the tray chevron and status icons with a consistent horizontal margin

### Requirement: Ultra-compact embedded UI scaling and reactive z-order
When embedded inside a small Windows taskbar (`<= 42` logical px), the widget SHALL scale down artwork, typography, padding, and playback buttons proportionally to fit without clipping, integrate visually with the taskbar, and proactively re-assert topmost visibility when the taskbar receives focus.

#### Scenario: Playback controls remain legible and clickable in small taskbar
- **WHEN** embedded mode renders inside a small Windows taskbar
- **THEN** the circular artwork, track title/artist, and Previous/Play-Pause/Next buttons SHALL remain fully visible, aligned inside the bar, and clickable without overlapping the taskbar border

#### Scenario: Clicking the Windows taskbar does not hide the embedded player
- **WHEN** the user clicks on the Windows taskbar while embedded mode is active
- **THEN** the embedded player SHALL quickly recover its topmost position above the taskbar surface without stealing keyboard focus
