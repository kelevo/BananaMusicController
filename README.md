<p align="center">
  <img src="./src/assets/branding/Demostracion.png" alt="Banana Music Controller" width="100%" />
</p>

# Banana Music Controller 🍌🎵

[![macOS](https://img.shields.io/badge/macOS-12%2B%20Compatible-000000?logo=apple&logoColor=white)](https://apple.com/macos)
[![Windows 11](https://img.shields.io/badge/Windows%2011-Compatible-0078D4?logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?logo=tauri&logoColor=white)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![OpenSpec](https://img.shields.io/badge/OpenSpec-Spec--Driven-7C3AED)](https://openspec.dev/)
[![Figma](https://img.shields.io/badge/Figma-Diseño%20UI%2FUX-F24E1E?logo=figma&logoColor=white)](https://www.figma.com/design/6EtsPeLus2Z8ar69ERekLE/Banana-Music-Controller?node-id=0-1&t=ioVvL8rUS4zmPQxr-1)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Widget multimedia flotante, minimalista y siempre visible (*Always-on-Top*) compatible de forma nativa con **macOS** (12.0+) y **Windows 11**. Sincroniza y controla la reproducción multimedia global de tu sistema (Spotify, Apple Music, Google Chrome, YouTube, SoundCloud, VLC, etc.) con una estética adaptativa inspirada en píldora, carátula circular con punch elástico al ritmo del bombo y un espectro bilateral de ondas de audio reactivo en tiempo real estilo After Effects.

---

## 🎨 Diseño UI/UX y Vista Previa (macOS & Windows 11)

Puedes explorar el sistema de diseño oficial (componentes, variantes **Dark / Liquid Glass / Acrílico**, Mini Reproductor, Barra de tareas e iconos) directamente en Figma:

👉 **[Abrir diseño oficial en Figma — Banana Music Controller](https://www.figma.com/design/6EtsPeLus2Z8ar69ERekLE/Banana-Music-Controller?node-id=0-1&t=ioVvL8rUS4zmPQxr-1)**

### macOS — Reproductor Normal y Mini (Dark vs. Liquid Glass)

<p align="center">
  <img src="./docs/media/MacOS.jpg" alt="Banana Music Controller macOS - Reproductor Normal y Mini en Dark y Liquid Glass" width="85%" />
</p>

### macOS — Ventana de Configuración

<p align="center">
  <img src="./docs/media/ConfiguracionBananaMusicControllerMacOS.png" alt="Ventana de Configuración Minimalista para macOS" width="420" />
</p>

### Windows 11 — Reproductor Normal (Negro vs. Acrílico) y Embebido en Barra de Tareas

<p align="center">
  <img src="./docs/media/Windows11.jpg" alt="Banana Music Controller Windows 11 - Reproductor Normal Negro/Acrílico y Embebido en Barra de Tareas" width="85%" />
</p>

### Windows 11 — Ventana de Configuración

<p align="center">
  <img src="./docs/media/ConfiguracionBananaMusicControllerWindows11.png" alt="Ventana de Configuración Minimalista para Windows 11" width="420" />
</p>

### Video de Demostración

<p align="center">
  <video src="./docs/media/Demo.mp4" controls width="100%"></video>
</p>

> 🎬 **¿No se reproduce incrustado en GitHub?** Puedes verlo directamente aquí: **[▶️ Ver Demo en video (`docs/media/Demo.mp4`)](./docs/media/Demo.mp4)**

---

## ✨ Características Principales

- 🎵 **Sincronización Global Multimedia:**
  - **macOS:** Detección de reproductores nativos (**Spotify**, **Apple Music**) y pestañas multimedia de **Safari**, **Google Chrome** y **Microsoft Edge** con limpieza automática de títulos y descarga de miniaturas en HD (YouTube/SoundCloud).
  - **Windows 11:** Integración profunda con GSMTC (*Global System Media Transport Controls*) vía WinRT con consulta multi-sesión activa.
  - **Jerarquía inteligente de reproducción (macOS & Windows):**
    - Si varias apps reproducen audio al mismo tiempo, prioriza automáticamente: **Spotify > Apple Music > Navegadores web (Safari, Chrome, Edge) > Otros reproductores**.
    - **Prevención de auto-apertura:** No abre reproductores cerrados por cuenta propia.
    - **Bloqueo preventivo de controles:** Desactiva visualmente los botones de acción si no hay ninguna aplicación multimedia activa.
- 🎨 **Estilos Visuales y Modos de Reproductor (macOS & Windows):**
  - **Estilos en macOS (`Dark` y `Liquidglass`):** Alterna en vivo entre el estilo oscuro **Dark** y el estilo nativo **Liquid Glass** de macOS 26/27 (`NSGlassEffectView` con borde especular degradado `LiquidGlass_stroke`, tinte dinámico sutil de la carátula, contenedor de botones sin fondo y fallback automático a `NSVisualEffectView` en versiones previas de macOS).
  - **Mini Reproductor (macOS):** Modo ultra-compacto de tamaño fijo (`222×42 px`) sin barra de progreso, conservando carátula circular animada, título/artista y controles compactos proporcionales en ambos estilos (`Dark` y `Liquidglass`).
  - **Estilos en Windows 11 (`Normal` y `Acrilica`):** En modo flotante alterna entre el acabado oscuro clásico y el estilo **Acrílico** translúcido con tinte dinámico de la carátula, borde especular sutil y controles transparentes.
  - **Embebido en Barra de Tareas (Windows 11/10):** Se integra de forma transparente dentro de la barra de tareas (superior o inferior, tamaño pequeño o estándar) con resplandor ambiental contrastante detrás de carátula/título/artista, animación de audio amplificada dentro del recorte de la barra, posición izquierda (respetando iconos de apps vía UI Automation) o derecha, selector multi-monitor y persistencia visual al abrir paneles de Windows (Acciones Rápidas, Notificaciones, Menú Inicio).
  - **Ventana de Configuración Minimalista (macOS & Windows 11):** Accesible desde la barra de menús (macOS) o System Tray (Windows) con diseño unificado `#0F0F0F`, logotipo renovado de Banana Music Controller, selectores adaptados por SO, firma de **Kelevo Estudio** y persistencia automática en `settings.json`.
  - **Paleta Dinámica Adaptativa:** Extracción en tiempo real de 4 colores armónicos de la carátula (y paleta monocromática blanco y negro dedicada para Apple Music) para generar el degradado de fondo y las ondas.
- 🟡 **Carátula Circular Edge-to-Edge con Efecto Punch:** Medallón circular centrado que pulsa elásticamente en GPU al compás de los bajos (*bass*). Los nuevos iconos oficiales (Safari, Apple Music, Spotify, Chrome) y carátulas de álbum llenan el 100% de la circunferencia sin bordes sobrantes.
- 🌊 **Visualizador de Espectro Bilateral Dinámico (AGC + Multi-Banda):** Espectro de ondas de 3 capas concéntricas con simetría en espejo estilo After Effects:
  - **Control Automático de Ganancia (AGC) y detección de transitorios:** Evita que las alas se queden saturadas en el máximo durante canciones con bajos continuos, respondiendo con ataque rápido y caída ágil a cada golpe del ritmo.
  - **Respuesta multi-banda:** Capa exterior impulsada por `bass` (bombo), intermedia por `bass + mid` (voces/melodía) e interior por `mid + treble` (percusión/brillo), permaneciendo completamente en reposo cuando no hay audio reproduciéndose.
  - En **macOS**: Captura y filtrado IIR en tiempo real mediante **CoreAudio**.
  - En **Windows**: Captura por hardware mediante **WASAPI Loopback**.
- 📌 **Ventana Flotante Inteligente:**
  - Sin bordes nativos ni marco (`decorations: false`, `transparent: true`).
  - Arrastre libre con clic izquierdo hacia cualquier posición de tu pantalla.
  - **Snap rápido:** Doble clic sobre el widget para enviarlo a la esquina inferior derecha del monitor activo, respetando el Dock y la barra de menú en macOS, o la barra de tareas en Windows.
  - Menú contextual nativo con clic derecho para cerrar o alinear.
- 🔕 **Modo Tray-Only (Sin Saturar tu Espacio de Trabajo):**
  - **macOS:** Configurado como accesorio del sistema (`LSUIElement` / `ActivationPolicy::Accessory`), por lo que **no aparece en el Dock**, habitando únicamente en la barra de menús superior.
  - **Windows 11:** Estilo `WS_EX_TOOLWINDOW` para que **no aparezca en la barra de tareas**, gestionándose exclusivamente desde la bandeja del sistema (*System Tray*).
- ⚡ **Rendimiento Ultraligero:** Construido con Tauri v2 y Rust. Consume menos de 35 MB de RAM y menos de 0.1% de CPU.
- 🛡️ **Cero Interrupciones de Audio:** Arquitectura desacoplada en hilos dedicados para evitar cortes o micro-stuttering en el sonido.

---

## 🚀 Instalación y Descarga

Puedes descargar el instalador oficial o el ejecutable directo desde la sección de **[Releases](https://github.com/kelevo/Banana-Music-Controller/releases)**:

### macOS (Apple Silicon & Intel)
1. **Instalador Oficial DMG (`banana-music-controller_0.1.0_aarch64.dmg`):**  
   Instalador personalizado con diseño minimalista `#0F0F0F` de **Kelevo Estudio**: abre la imagen de disco y arrastra el nuevo icono oficial de **Banana Music Controller** hacia tu carpeta de **Aplicaciones**.
2. **Aplicación directa (`banana-music-controller.app`):**  
   Ejecutable directo empaquetado para macOS 12.0+ (Liquid Glass nativo en macOS 26/27+).

### Windows 11
1. **Instalador Oficial (`banana-music-controller_0.1.0_x64-setup.exe`):**  
   Asistente de instalación de Windows con accesos directos en el Menú Inicio y Escritorio.
2. **Versión Portable (`banana-music-controller.exe`):**  
   Binario único ejecutable sin necesidad de instalación.

---

## 🎮 Controles y Gestos

| Acción | Gesto / Control |
|---|---|
| **Mover widget** | Clic izquierdo sostenido y arrastrar (fuera de botones) |
| **Alinear a la esquina** | Doble clic sobre el widget |
| **Menú contextual** | Clic derecho sobre el widget (Configuración / Alinear / Cerrar) |
| **Configuración** | Clic derecho en el icono de la Barra de Menús / System Tray → `Configuración` |
| **Controles de música** | Play / Pause, Canción anterior, Canción siguiente |
| **Buscar posición (Seek)** | Clic o arrastre en la barra de progreso (modo Normal) |
| **System Tray / Menú Bar** | Clic izquierdo alterna visibilidad / Clic derecho abre menú de control |

---

## 🛠️ Desarrollo Local

### Requisitos Previos

- [Node.js](https://nodejs.org/) (versión 18 o superior)
- [Rust](https://www.rust-lang.org/tools/install) (versión 1.77+)
- **En macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **En Windows:** [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)

### Instrucciones de Configuración

1. **Clonar el repositorio:**
   ```bash
   git clone https://github.com/kelevo/Banana-Music-Controller.git
   cd Banana-Music-Controller
   ```

2. **Instalar dependencias de Node:**
   ```bash
   npm install
   ```

3. **Iniciar en entorno de desarrollo:**
   ```bash
   npm run tauri dev
   ```

4. **Compilar para producción (Instaladores NSIS / DMG):**
   ```bash
   npm run tauri build
   ```
   - **En macOS:** El instalador se generará en `src-tauri/target/release/bundle/dmg/`.
   - **En Windows:** El instalador se generará en `src-tauri/target/release/bundle/nsis/`.

---

## 📐 Flujo de Trabajo con OpenSpec (Spec-Driven Development)

Este proyecto utiliza **[OpenSpec](https://openspec.dev/)** como fuente de verdad para documentar el comportamiento actual del sistema y planificar nuevos cambios antes de escribir código.

### Estructura de `openspec/`
- `openspec/specs/`: Especificaciones vivas por capacidad (`cross-platform-support`, `tray-only-and-audio-visualizer`, `macos-dock-mini-player`, `windows-taskbar-embedded-player`, `settings-window-and-tray-config`), incluyendo el respaldo histórico de las especificaciones previas.
- `openspec/changes/`: Propuestas, diseños, tareas y *delta specs* de los cambios en curso (con `archive/` para cambios finalizados).
- `openspec/config.yaml`: Configuración del esquema `spec-driven`, idioma y contexto técnico del proyecto.
- `.agents/skills/` y `.agents/workflows/`: Las **12 skills y workflows completos** de OpenSpec configurados para Antigravity (`/opsx:explore`, `/opsx:propose`, `/opsx:new`, `/opsx:continue`, `/opsx:ff`, `/opsx:apply`, `/opsx:update`, `/opsx:verify`, `/opsx:sync`, `/opsx:archive`, `/opsx:bulk-archive`, `/opsx:onboard`).

### Comandos útiles de OpenSpec CLI
```bash
# Listar todas las especificaciones activas
openspec list --specs

# Validar especificaciones y cambios con reglas estrictas
openspec validate --all --strict

# Abrir el panel interactivo de specs y cambios
openspec view
```

---

## 🏗️ Arquitectura del Proyecto

```text
Banana-Music-Controller/
├── .agents/                        # Skills y workflows completos de OpenSpec para Antigravity
│   ├── skills/openspec-*/          # 12 skills de OpenSpec (SKILL.md)
│   └── workflows/opsx-*.md         # 12 workflows OPSX
├── openspec/                       # Especificaciones y cambios gestionados con OpenSpec
│   ├── config.yaml                 # Contexto técnico y reglas de OpenSpec
│   ├── specs/                      # Fuente de verdad por capacidad (incluye respaldo legacy)
│   └── changes/                    # Propuestas activas y archive/
├── public/                         # Favicon e iconos web públicos
├── src/                            # Frontend en React 19 + TypeScript
│   ├── assets/                     # Branding (Demostracion.svg, logos Kelevo/Banana) e iconos oficiales
│   ├── components/                 # AudioWidget, AudioWaveSpectrum, ArtworkSection, SettingsWindow...
│   ├── hooks/                      # useAudioProgress, useMarquee...
│   ├── styles/                     # Estilos del widget (Dark / Liquid Glass / Mini) y configuración
│   └── utils/                      # Extractor cromático de paletas de carátulas
├── src-tauri/                      # Backend en Rust (Tauri v2)
│   ├── icons/                      # Iconos oficiales (.icns, .ico, tray@2x, dmg-background.png)
│   ├── src/
│   │   ├── audio_visualizer.rs     # Captura loopback + AGC/transitorios (CoreAudio / WASAPI)
│   │   ├── media_controller.rs     # Coordinador multimedia desacoplado (GSMTC y jerarquía de sesiones)
│   │   ├── media_controller_macos.rs # Integración con Spotify, Apple Music, Safari y Chrome en macOS
│   │   ├── settings.rs             # Persistencia de preferencias en settings.json
│   │   ├── window_manager.rs       # Liquid Glass (NSGlassEffectView), Mini macOS, Embebido Windows y Snap
│   │   └── lib.rs                  # Setup de Tauri, System Tray y manejadores IPC
│   ├── Info.plist                  # Configuración macOS (LSUIElement para modo sin Dock)
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── README.md
```

---

## 👤 Créditos y Autoría

- **Desarrollador Principal:** [Patrick J. Hernandez](https://github.com/kelevo)
- **Diseño & Estudio:** Kelevo Estudio — Banana Music Controller

---

## 📄 Licencia

Este proyecto es de código abierto bajo la licencia [MIT](LICENSE).
