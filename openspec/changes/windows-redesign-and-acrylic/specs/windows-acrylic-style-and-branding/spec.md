# Spec Delta

## Purpose

Proveer identidad visual renovada en Windows 11 mediante nuevos iconos oficiales de aplicación y System Tray sin rastros de activos anteriores, la variante acrílica para el widget flotante y documentación/organización limpia de capturas de Windows.

## ADDED Requirements

### Requirement: Official Windows application icon replacement without legacy traces
The Windows application SHALL use `IconoDockTareasBlanco.svg` as the single source for its `.ico`, PNG sizes, Windows Store/tile icons, and public web favicon, and MUST remove obsolete previous icon files and unused branding directories.

#### Scenario: Application icon renders across Windows shell and executable
- **WHEN** the application is built or launched on Windows 11
- **THEN** the Start Menu, executable file icon, window icon, and web favicon SHALL display the new white Banana icon generated from `IconoDockTareasBlanco.svg`
- **AND** obsolete icon files and temporary UI source folders SHALL no longer remain in the repository

### Requirement: Official Windows System Tray icon replacement
The Windows System Tray and taskbar overflow menu SHALL display the icon generated from `IconoBarraMenusTareasBlanco.svg`, replacing all traces of the previous tray icon on Windows without altering the macOS Menu Bar icon.

#### Scenario: Tray icon renders cleanly in Windows notification overflow menu
- **WHEN** Banana Music Controller runs on Windows 11
- **THEN** the System Tray / overflow menu SHALL display the crisp white icon generated from `IconoBarraMenusTareasBlanco.svg`

### Requirement: Windows 11 Acrylic floating widget style
When the player is in floating (`normal`) mode on Windows and the user selects the `"acrylic"` (`Acrilica`) style, the floating widget SHALL render a translucent Windows 11 acrylic surface with subtle specular border, dynamic cover-art color tint on the left side, and transparent playback control pill background.

#### Scenario: Switching floating widget between Normal and Acrylic styles on Windows
- **WHEN** the user toggles the Style switch between `"Normal"` and `"Acrilica"` while in floating mode on Windows
- **THEN** the floating widget SHALL immediately switch between the opaque dark gradient style and the translucent Windows 11 acrylic style without restarting the app

#### Scenario: Acrylic style does not override embedded taskbar mode
- **WHEN** the user switches to embedded taskbar mode while `"Acrilica"` is selected
- **THEN** the taskbar embedded player SHALL retain its dedicated transparent embedded layout with contrasting glow rather than applying the floating acrylic card frame

### Requirement: Windows UI preview assets and README documentation
The repository SHALL store the Windows preview screenshots under `./UIWindows/` alongside `./UIMacOS/` and document the Windows 11 Normal, Acrylic, Embedded Taskbar, and Settings views in `README.md`.

#### Scenario: Developer views project README
- **WHEN** a user opens `README.md`
- **THEN** the document SHALL display both the macOS and Windows 11 preview screenshots (`./UIWindows/Windows11.jpg` and `./UIWindows/ConfiguracionBananaMusicControllerWindows11.png`) and describe the Windows Acrylic style and redesigned Settings window
