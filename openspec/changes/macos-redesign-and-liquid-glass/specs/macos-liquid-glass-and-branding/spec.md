## Purpose

Incorporar en macOS el estilo visual nativo Liquid Glass seleccionable frente al estilo Dark, renovar los iconos de fuentes multimedia (Apple Music y Safari), actualizar los iconos oficiales de la aplicación y la barra de menús, configurar el fondo personalizado del instalador DMG y mostrar el nuevo banner en el README.

## ADDED Requirements

### Requirement: macOS visual style switching between Dark and Liquid Glass
On macOS, the player widget SHALL support two selectable visual styles — `Dark` and `Liquidglass` — in both Normal and Mini player modes, applying native macOS Liquid Glass translucency when `Liquidglass` is active and restoring the solid dark pill background when `Dark` is active.

#### Scenario: Switching to Liquid Glass style in Normal or Mini mode
- **WHEN** the user selects `Liquidglass` in macOS settings while in Normal or Mini mode
- **THEN** the player window SHALL apply native macOS Liquid Glass rendering with a rounded specular border matching the pill shape and a subtle tint derived from the active artwork color

#### Scenario: Switching back to Dark style
- **WHEN** the user selects `Dark` in macOS settings
- **THEN** the native Liquid Glass effect SHALL be cleared and the widget SHALL render with the solid dark gradient background

#### Scenario: Fallback on macOS versions without Liquid Glass API
- **WHEN** `Liquidglass` style is selected on a macOS version that does not support native `NSGlassEffectView`
- **THEN** the system SHALL fall back gracefully to native macOS vibrancy translucency without crashing

### Requirement: Updated macOS media source icons and official app/menu bar icons
The application SHALL display the new official Apple Music and Safari icons when those sources play without album artwork, use the new white menu bar icon for the macOS Menu Bar tray, and bundle the new white squircle app icon across official macOS icon dimensions.

#### Scenario: Playing Apple Music or Safari without artwork
- **WHEN** audio plays from Apple Music or Safari on macOS without a track cover image
- **THEN** the circular artwork slot SHALL render the updated `IconoAppleMusic` or `IconoSafari` image filling the circle edge-to-edge

#### Scenario: Menu Bar and Application icons on macOS
- **WHEN** the application is installed or running on macOS
- **THEN** the Menu Bar icon SHALL use the updated white menu bar asset and the `.app` bundle icon SHALL use the generated macOS `.icns` and PNG icon set from the new app icon

### Requirement: Custom macOS DMG installer layout and README branding banner
The macOS DMG bundler configuration SHALL specify a `#0F0F0F` background layout featuring the centered instruction text `"Arrastra a Banana Music Controller hacia tu carpeta de apps"`, a left-pointing arrow, the Kelevo Estudio logo at bottom-right, and positioned `/Applications` (left) and app (right) icons, while `README.md` SHALL display the new branding banner at the top.

#### Scenario: DMG configuration matches minimalist installer design
- **WHEN** the macOS DMG bundle configuration is inspected or built
- **THEN** it SHALL reference the generated custom background image and place the Applications folder on the left and the app icon on the right

#### Scenario: README displays new main banner
- **WHEN** `README.md` is viewed
- **THEN** it SHALL display the moved `Demostracion.svg` branding banner at the top of the document
