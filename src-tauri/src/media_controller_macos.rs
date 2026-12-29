use crate::media_controller::{MediaSourceApp, MediaState, PlaybackStatus};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::ffi::{c_char, c_void, CStr, CString};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Default)]
struct CachedTrackArt {
    key: String,
    base64_data: Option<String>,
}

struct PausedBrowserRetention {
    browser_id: String,
    state: MediaState,
    recorded_at: Instant,
}

static ART_CACHE: Mutex<Option<CachedTrackArt>> = Mutex::new(None);
static LAST_DETECTED_APP: Mutex<MediaSourceApp> = Mutex::new(MediaSourceApp::Unknown);
static LAST_ACTIVE_BROWSER: Mutex<String> = Mutex::new(String::new());
static LAST_PLAYING_BROWSER: Mutex<Option<PausedBrowserRetention>> = Mutex::new(None);

const PAUSED_RETENTION_WINDOW: Duration = Duration::from_secs(300);

// ============================================================================
// CoreAudio FFI: Detección nativa de procesos con salida de audio activa (macOS 14.2+)
// ============================================================================

#[repr(C)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

const K_AUDIO_OBJECT_SYSTEM_OBJECT: u32 = 1;
const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;
const K_AUDIO_HARDWARE_PROPERTY_PROCESS_OBJECT_LIST: u32 = u32::from_be_bytes(*b"prs#");
const K_AUDIO_PROCESS_PROPERTY_PID: u32 = u32::from_be_bytes(*b"ppid");
const K_AUDIO_PROCESS_PROPERTY_BUNDLE_ID: u32 = u32::from_be_bytes(*b"pbid");
const K_AUDIO_PROCESS_PROPERTY_IS_RUNNING_OUTPUT: u32 = u32::from_be_bytes(*b"piro");
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_CF_NUMBER_SINT32_TYPE: isize = 3;
const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyDataSize(
        in_object_id: u32,
        in_address: *const AudioObjectPropertyAddress,
        in_qualifier_data_size: u32,
        in_qualifier_data: *const c_void,
        out_data_size: *mut u32,
    ) -> i32;

    fn AudioObjectGetPropertyData(
        in_object_id: u32,
        in_address: *const AudioObjectPropertyAddress,
        in_qualifier_data_size: u32,
        in_qualifier_data: *const c_void,
        io_data_size: *mut u32,
        out_data: *mut c_void,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringGetCString(
        the_string: *const c_void,
        buffer: *mut c_char,
        buffer_size: isize,
        encoding: u32,
    ) -> bool;
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    fn CFArrayGetCount(the_array: *const c_void) -> isize;
    fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
    fn CFDictionaryGetValue(the_dict: *const c_void, key: *const c_void) -> *const c_void;
    fn CFNumberGetValue(
        number: *const c_void,
        the_type: isize,
        value_ptr: *mut c_void,
    ) -> bool;
    fn CFRelease(cf: *const c_void);
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> *const c_void;
}

// IOKit FFI para fallback de teclas multimedia nativas (NX_KEYTYPE_PLAY/NEXT/PREVIOUS)
#[repr(C)]
#[derive(Clone, Copy)]
struct IOGPoint {
    x: i16,
    y: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NXEventDataCompound {
    reserved: i16,
    sub_type: i16,
    data1: i32,
    data2: i32,
    rest: [i32; 7],
}

const NX_SYSDEFINED: u32 = 14;
const NX_SUBTYPE_AUX_CONTROL_BUTTONS: i16 = 8;
const NX_KEYTYPE_PLAY: u32 = 16;
const NX_KEYTYPE_NEXT: u32 = 17;
const NX_KEYTYPE_PREVIOUS: u32 = 18;
const K_IO_HID_PARAM_CONNECT_TYPE: u32 = 1;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
    fn IOServiceOpen(service: u32, owning_task: u32, r#type: u32, connect: *mut u32) -> i32;
    fn IOServiceClose(connect: u32) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOHIDPostEvent(
        connect: u32,
        event_type: u32,
        location: IOGPoint,
        event_data: *const NXEventDataCompound,
        event_data_version: u32,
        event_flags: u32,
        options: u32,
    ) -> i32;
}

unsafe extern "C" {
    fn mach_task_self() -> u32;
}

#[derive(Debug, Clone)]
struct ActiveAudioProcess {
    bundle_id: String,
}

#[derive(Debug, Clone)]
struct CoreAudioSnapshot {
    supported: bool,
    processes: Vec<ActiveAudioProcess>,
}

unsafe fn cfstring_to_string(cf_str: *const c_void) -> Option<String> {
    if cf_str.is_null() {
        return None;
    }
    let mut buf = [0i8; 1024];
    let ok = unsafe {
        CFStringGetCString(
            cf_str,
            buf.as_mut_ptr(),
            buf.len() as isize,
            K_CF_STRING_ENCODING_UTF8,
        )
    };
    if ok {
        let cstr = unsafe { CStr::from_ptr(buf.as_ptr()) };
        cstr.to_str().ok().map(|s| s.to_string())
    } else {
        None
    }
}

/// Consulta a CoreAudio (macOS 14.2+) qué procesos están emitiendo audio activamente en este instante.
/// En macOS 12–14.1 donde `kAudioHardwarePropertyProcessObjectList` no existe, retorna `supported: false`.
fn query_active_audio_processes() -> CoreAudioSnapshot {
    let list_addr = AudioObjectPropertyAddress {
        selector: K_AUDIO_HARDWARE_PROPERTY_PROCESS_OBJECT_LIST,
        scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };

    let mut data_size: u32 = 0;
    let status = unsafe {
        AudioObjectGetPropertyDataSize(
            K_AUDIO_OBJECT_SYSTEM_OBJECT,
            &list_addr,
            0,
            std::ptr::null(),
            &mut data_size,
        )
    };

    if status != 0 {
        return CoreAudioSnapshot {
            supported: false,
            processes: Vec::new(),
        };
    }

    if data_size == 0 {
        return CoreAudioSnapshot {
            supported: true,
            processes: Vec::new(),
        };
    }

    let count = (data_size as usize) / std::mem::size_of::<u32>();
    let mut object_ids = vec![0u32; count];
    let status = unsafe {
        AudioObjectGetPropertyData(
            K_AUDIO_OBJECT_SYSTEM_OBJECT,
            &list_addr,
            0,
            std::ptr::null(),
            &mut data_size,
            object_ids.as_mut_ptr() as *mut c_void,
        )
    };

    if status != 0 {
        return CoreAudioSnapshot {
            supported: false,
            processes: Vec::new(),
        };
    }

    let self_pid = std::process::id() as i32;
    let mut active = Vec::new();

    let running_addr = AudioObjectPropertyAddress {
        selector: K_AUDIO_PROCESS_PROPERTY_IS_RUNNING_OUTPUT,
        scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let pid_addr = AudioObjectPropertyAddress {
        selector: K_AUDIO_PROCESS_PROPERTY_PID,
        scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };
    let bundle_addr = AudioObjectPropertyAddress {
        selector: K_AUDIO_PROCESS_PROPERTY_BUNDLE_ID,
        scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        element: K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    };

    for obj_id in object_ids {
        let mut is_running: u32 = 0;
        let mut running_size = std::mem::size_of::<u32>() as u32;
        let st = unsafe {
            AudioObjectGetPropertyData(
                obj_id,
                &running_addr,
                0,
                std::ptr::null(),
                &mut running_size,
                &mut is_running as *mut u32 as *mut c_void,
            )
        };
        if st != 0 || is_running == 0 {
            continue;
        }

        let mut pid: i32 = 0;
        let mut pid_size = std::mem::size_of::<i32>() as u32;
        let _ = unsafe {
            AudioObjectGetPropertyData(
                obj_id,
                &pid_addr,
                0,
                std::ptr::null(),
                &mut pid_size,
                &mut pid as *mut i32 as *mut c_void,
            )
        };
        if pid == self_pid {
            continue;
        }

        let mut cf_bundle: *const c_void = std::ptr::null();
        let mut bundle_size = std::mem::size_of::<*const c_void>() as u32;
        let bst = unsafe {
            AudioObjectGetPropertyData(
                obj_id,
                &bundle_addr,
                0,
                std::ptr::null(),
                &mut bundle_size,
                &mut cf_bundle as *mut *const c_void as *mut c_void,
            )
        };

        let bundle_id = if bst == 0 && !cf_bundle.is_null() {
            let s = unsafe { cfstring_to_string(cf_bundle) }.unwrap_or_default();
            unsafe { CFRelease(cf_bundle) };
            s
        } else {
            String::new()
        };

        if !bundle_id.is_empty() {
            active.push(ActiveAudioProcess { bundle_id });
        }
    }

    CoreAudioSnapshot {
        supported: true,
        processes: active,
    }
}

/// Lee el título de la ventana principal visible de una aplicación macOS mediante CoreGraphics
/// (útil para Firefox/Zen y como fallback cuando Apple Events está bloqueado).
fn get_window_title_for_owner_names(owner_names: &[&str]) -> Option<String> {
    let list = unsafe {
        CGWindowListCopyWindowInfo(
            K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS,
            0,
        )
    };
    if list.is_null() {
        return None;
    }

    let owner_key_c = CString::new("kCGWindowOwnerName").ok()?;
    let name_key_c = CString::new("kCGWindowName").ok()?;
    let layer_key_c = CString::new("kCGWindowLayer").ok()?;

    let owner_key = unsafe {
        CFStringCreateWithCString(std::ptr::null(), owner_key_c.as_ptr(), K_CF_STRING_ENCODING_UTF8)
    };
    let name_key = unsafe {
        CFStringCreateWithCString(std::ptr::null(), name_key_c.as_ptr(), K_CF_STRING_ENCODING_UTF8)
    };
    let layer_key = unsafe {
        CFStringCreateWithCString(std::ptr::null(), layer_key_c.as_ptr(), K_CF_STRING_ENCODING_UTF8)
    };

    let mut found: Option<String> = None;
    let count = unsafe { CFArrayGetCount(list) };
    for i in 0..count {
        let dict = unsafe { CFArrayGetValueAtIndex(list, i) };
        if dict.is_null() {
            continue;
        }
        let mut layer: i32 = 0;
        let layer_ref = unsafe { CFDictionaryGetValue(dict, layer_key) };
        if !layer_ref.is_null() {
            let _ = unsafe {
                CFNumberGetValue(
                    layer_ref,
                    K_CF_NUMBER_SINT32_TYPE,
                    &mut layer as *mut i32 as *mut c_void,
                )
            };
        }
        if layer != 0 {
            continue;
        }

        let owner_ref = unsafe { CFDictionaryGetValue(dict, owner_key) };
        let Some(owner) = (unsafe { cfstring_to_string(owner_ref) }) else {
            continue;
        };
        if !owner_names
            .iter()
            .any(|expected| owner.eq_ignore_ascii_case(expected))
        {
            continue;
        }

        let name_ref = unsafe { CFDictionaryGetValue(dict, name_key) };
        if let Some(title) = unsafe { cfstring_to_string(name_ref) } {
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                found = Some(trimmed.to_string());
                break;
            }
        }
    }

    unsafe {
        if !owner_key.is_null() {
            CFRelease(owner_key);
        }
        if !name_key.is_null() {
            CFRelease(name_key);
        }
        if !layer_key.is_null() {
            CFRelease(layer_key);
        }
        CFRelease(list);
    }

    found
}

/// Envía una tecla multimedia nativa de macOS (NX_KEYTYPE_PLAY/NEXT/PREVIOUS) vía IOKit HID.
/// No roba el foco de la ventana y funciona universalmente en todos los navegadores (incluidos Chrome y Firefox).
fn send_macos_media_key(key_type: u32) -> bool {
    let class_name = match CString::new("IOHIDSystem") {
        Ok(c) => c,
        Err(_) => return false,
    };

    unsafe {
        let matching = IOServiceMatching(class_name.as_ptr());
        if matching.is_null() {
            return false;
        }
        let service = IOServiceGetMatchingService(0, matching);
        if service == 0 {
            return false;
        }

        let mut connect: u32 = 0;
        let open_res = IOServiceOpen(
            service,
            mach_task_self(),
            K_IO_HID_PARAM_CONNECT_TYPE,
            &mut connect,
        );
        IOObjectRelease(service);
        if open_res != 0 || connect == 0 {
            return false;
        }

        let loc = IOGPoint { x: 0, y: 0 };

        let down_data = NXEventDataCompound {
            reserved: 0,
            sub_type: NX_SUBTYPE_AUX_CONTROL_BUTTONS,
            data1: ((key_type << 16) | 0x0A00) as i32,
            data2: -1,
            rest: [0; 7],
        };
        let up_data = NXEventDataCompound {
            reserved: 0,
            sub_type: NX_SUBTYPE_AUX_CONTROL_BUTTONS,
            data1: ((key_type << 16) | 0x0B00) as i32,
            data2: -1,
            rest: [0; 7],
        };

        let r1 = IOHIDPostEvent(connect, NX_SYSDEFINED, loc, &down_data, 2, 0x0A00, 0);
        let r2 = IOHIDPostEvent(connect, NX_SYSDEFINED, loc, &up_data, 2, 0x0B00, 0);
        IOServiceClose(connect);

        r1 == 0 && r2 == 0
    }
}

// ============================================================================
// Registro declarativo de navegadores soportados en macOS
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserEngine {
    Chromium,
    Safari,
    Gecko,
}

#[derive(Debug, Clone, PartialEq)]
struct BrowserSpec {
    id: &'static str,
    display_name: &'static str,
    applescript_app: &'static str,
    owner_names: &'static [&'static str],
    process_patterns: &'static [&'static str],
    bundle_prefixes: &'static [&'static str],
    engine: BrowserEngine,
    source_app: MediaSourceApp,
    accent_color: &'static str,
}

const BROWSER_REGISTRY: &[BrowserSpec] = &[
    BrowserSpec {
        id: "chrome",
        display_name: "Google Chrome",
        applescript_app: "Google Chrome",
        owner_names: &["Google Chrome"],
        process_patterns: &["/Google Chrome.app/Contents/MacOS/Google Chrome"],
        bundle_prefixes: &["com.google.chrome"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Chrome,
        accent_color: "#4285F4",
    },
    BrowserSpec {
        id: "chrome-canary",
        display_name: "Google Chrome Canary",
        applescript_app: "Google Chrome Canary",
        owner_names: &["Google Chrome Canary"],
        process_patterns: &["/Google Chrome Canary.app/Contents/MacOS/"],
        bundle_prefixes: &["com.google.chrome.canary"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Chrome,
        accent_color: "#F4B400",
    },
    BrowserSpec {
        id: "safari",
        display_name: "Safari",
        applescript_app: "Safari",
        owner_names: &["Safari"],
        process_patterns: &["/Safari.app/Contents/MacOS/Safari"],
        bundle_prefixes: &["com.apple.safari", "com.apple.webkit"],
        engine: BrowserEngine::Safari,
        source_app: MediaSourceApp::Safari,
        accent_color: "#007AFF",
    },
    BrowserSpec {
        id: "brave",
        display_name: "Brave",
        applescript_app: "Brave Browser",
        owner_names: &["Brave Browser"],
        process_patterns: &["/Brave Browser.app/Contents/MacOS/"],
        bundle_prefixes: &["com.brave.browser"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Brave,
        accent_color: "#FB542B",
    },
    BrowserSpec {
        id: "arc",
        display_name: "Arc",
        applescript_app: "Arc",
        owner_names: &["Arc"],
        process_patterns: &["/Arc.app/Contents/MacOS/Arc"],
        bundle_prefixes: &["company.thebrowser.browser"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Arc,
        accent_color: "#4F46E5",
    },
    BrowserSpec {
        id: "edge",
        display_name: "Microsoft Edge",
        applescript_app: "Microsoft Edge",
        owner_names: &["Microsoft Edge"],
        process_patterns: &["/Microsoft Edge.app/Contents/MacOS/"],
        bundle_prefixes: &["com.microsoft.edgemac"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Edge,
        accent_color: "#0078D4",
    },
    BrowserSpec {
        id: "opera",
        display_name: "Opera",
        applescript_app: "Opera",
        owner_names: &["Opera", "Opera GX"],
        process_patterns: &[
            "/Opera.app/Contents/MacOS/Opera",
            "/Opera GX.app/Contents/MacOS/Opera",
        ],
        bundle_prefixes: &["com.operasoftware.opera"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Opera,
        accent_color: "#FF1B2D",
    },
    BrowserSpec {
        id: "vivaldi",
        display_name: "Vivaldi",
        applescript_app: "Vivaldi",
        owner_names: &["Vivaldi"],
        process_patterns: &["/Vivaldi.app/Contents/MacOS/Vivaldi"],
        bundle_prefixes: &["com.vivaldi.vivaldi"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Vivaldi,
        accent_color: "#EF3939",
    },
    BrowserSpec {
        id: "chromium",
        display_name: "Chromium",
        applescript_app: "Chromium",
        owner_names: &["Chromium"],
        process_patterns: &["/Chromium.app/Contents/MacOS/Chromium"],
        bundle_prefixes: &["org.chromium.chromium"],
        engine: BrowserEngine::Chromium,
        source_app: MediaSourceApp::Chrome,
        accent_color: "#4285F4",
    },
    BrowserSpec {
        id: "firefox",
        display_name: "Firefox",
        applescript_app: "Firefox",
        owner_names: &["Firefox", "firefox"],
        process_patterns: &["/Firefox.app/Contents/MacOS/firefox"],
        bundle_prefixes: &["org.mozilla.firefox", "org.mozilla.plugincontainer"],
        engine: BrowserEngine::Gecko,
        source_app: MediaSourceApp::Firefox,
        accent_color: "#FF7139",
    },
    BrowserSpec {
        id: "zen",
        display_name: "Zen Browser",
        applescript_app: "Zen Browser",
        owner_names: &["Zen Browser", "Zen", "zen"],
        process_patterns: &[
            "/Zen Browser.app/Contents/MacOS/",
            "/Zen.app/Contents/MacOS/",
        ],
        bundle_prefixes: &["app.zen-browser.zen", "io.github.zen-browser.zen"],
        engine: BrowserEngine::Gecko,
        source_app: MediaSourceApp::Firefox,
        accent_color: "#7C3AED",
    },
];

/// Comprueba de forma segura si un proceso está en ejecución sin sufrir el truncamiento de 15 caracteres de `pgrep -x`.
fn is_app_running(short_name: &str) -> bool {
    Command::new("pgrep")
        .arg("-x")
        .arg(short_name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn is_browser_running(spec: &BrowserSpec) -> bool {
    spec.process_patterns.iter().any(|pattern| {
        Command::new("pgrep")
            .arg("-f")
            .arg(pattern)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn match_browser_by_bundle_id(bundle_id: &str) -> Option<&'static BrowserSpec> {
    let lower = bundle_id.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return None;
    }
    // Priorizar prefijos más específicos primero (ej. com.google.chrome.canary antes que com.google.chrome)
    let mut best: Option<(&'static BrowserSpec, usize)> = None;
    for spec in BROWSER_REGISTRY {
        for prefix in spec.bundle_prefixes {
            if lower == *prefix
                || lower.starts_with(&format!("{}.", prefix))
                || lower.starts_with(prefix)
            {
                let len = prefix.len();
                if best.map(|(_, b)| len > b).unwrap_or(true) {
                    best = Some((spec, len));
                }
            }
        }
    }
    best.map(|(s, _)| s)
}

fn browser_has_active_audio(spec: &BrowserSpec, audio: &CoreAudioSnapshot) -> bool {
    if !audio.supported {
        return false;
    }
    audio.processes.iter().any(|proc_info| {
        match_browser_by_bundle_id(&proc_info.bundle_id)
            .map(|matched| matched.id == spec.id)
            .unwrap_or(false)
    })
}

fn find_browser_by_id(id: &str) -> Option<&'static BrowserSpec> {
    BROWSER_REGISTRY.iter().find(|b| b.id == id)
}

/// Selecciona el mejor candidato respetando prioridad estricta:
/// 1. Primer candidato en estado `Playing` (ordenado: Spotify > Apple Music > Navegadores con audio activo).
/// 2. Si ninguno está reproduciendo, primer candidato en estado `Paused`.
fn select_best_candidate(
    playing_candidates: Vec<MediaState>,
    paused_candidates: Vec<MediaState>,
) -> MediaState {
    if let Some(active) = playing_candidates.into_iter().next() {
        return active;
    }
    if let Some(paused) = paused_candidates.into_iter().next() {
        return paused;
    }
    MediaState::default()
}

/// Consulta el estado multimedia en macOS con prioridad estricta:
/// 1. Spotify > Apple Music > Navegadores (Google Chrome, Safari, Brave, Arc, Edge, Opera, Vivaldi, Firefox, Zen).
/// 2. Usa CoreAudio (macOS 14.2+) para confirmar qué navegador está emitiendo audio real, evitando que Safari
///    u otro navegador inactivo bloquee al navegador que realmente está reproduciendo.
pub fn fetch_media_snapshot_macos() -> MediaState {
    let spotify_running = is_app_running("Spotify");
    let music_running = is_app_running("Music");
    let running_browsers: Vec<&'static BrowserSpec> = BROWSER_REGISTRY
        .iter()
        .filter(|spec| is_browser_running(spec))
        .collect();

    if !spotify_running && !music_running && running_browsers.is_empty() {
        if let Ok(mut guard) = LAST_PLAYING_BROWSER.lock() {
            *guard = None;
        }
        return MediaState::default();
    }

    let mut playing_candidates: Vec<MediaState> = Vec::new();
    let mut paused_candidates: Vec<MediaState> = Vec::new();

    // 1. Spotify nativo (Prioridad #1)
    if spotify_running {
        if let Some(state) = fetch_from_spotify() {
            if state.status == PlaybackStatus::Playing {
                playing_candidates.push(state);
            } else if state.status == PlaybackStatus::Paused {
                paused_candidates.push(state);
            }
        }
    }

    // 2. Apple Music (Prioridad #2)
    if music_running {
        if let Some(state) = fetch_from_apple_music() {
            if state.status == PlaybackStatus::Playing {
                playing_candidates.push(state);
            } else if state.status == PlaybackStatus::Paused {
                paused_candidates.push(state);
            }
        }
    }

    // Si Spotify o Apple Music ya están reproduciendo activamente, no hace falta sondear navegadores
    if let Some(native_active) = playing_candidates.into_iter().next() {
        if let Ok(mut guard) = LAST_DETECTED_APP.lock() {
            *guard = native_active.source_app.clone();
        }
        return native_active;
    }

    // 3. Navegadores en ejecución: consultar CoreAudio para saber cuáles emiten audio real
    let audio_snapshot = query_active_audio_processes();
    let mut browser_playing: Vec<MediaState> = Vec::new();
    let mut browser_paused: Vec<MediaState> = Vec::new();

    // 3a. Evaluar primero los navegadores que CoreAudio confirma con salida de audio activa
    if audio_snapshot.supported {
        for spec in &running_browsers {
            if browser_has_active_audio(spec, &audio_snapshot) {
                if let Some(mut state) = fetch_from_browser(spec, true) {
                    state.status = PlaybackStatus::Playing;
                    if let Ok(mut guard) = LAST_ACTIVE_BROWSER.lock() {
                        *guard = spec.id.to_string();
                    }
                    if let Ok(mut retention) = LAST_PLAYING_BROWSER.lock() {
                        *retention = Some(PausedBrowserRetention {
                            browser_id: spec.id.to_string(),
                            state: state.clone(),
                            recorded_at: Instant::now(),
                        });
                    }
                    browser_playing.push(state);
                }
            }
        }
    } else {
        // Fallback para macOS 12–14.1 (sin Process Object List en CoreAudio):
        // Sondear navegadores en ejecución por JS / pestañas multimedia sin fallback ciego de Safari.
        for spec in &running_browsers {
            if let Some(state) = fetch_from_browser(spec, false) {
                if state.status == PlaybackStatus::Playing {
                    if let Ok(mut guard) = LAST_ACTIVE_BROWSER.lock() {
                        *guard = spec.id.to_string();
                    }
                    browser_playing.push(state);
                } else if state.status == PlaybackStatus::Paused {
                    browser_paused.push(state);
                }
            }
        }
    }

    // 3b. Si ningún navegador está emitiendo audio ahora, conservar brevemente el último navegador
    // que estuvo reproduciendo (en estado Paused) para que el usuario pueda reanudar con Play.
    if browser_playing.is_empty() && browser_paused.is_empty() {
        if let Ok(mut retention_guard) = LAST_PLAYING_BROWSER.lock() {
            if let Some(ret) = retention_guard.as_ref() {
                let still_running = running_browsers.iter().any(|b| b.id == ret.browser_id);
                if still_running && ret.recorded_at.elapsed() <= PAUSED_RETENTION_WINDOW {
                    let mut paused_state = ret.state.clone();
                    paused_state.status = PlaybackStatus::Paused;
                    browser_paused.push(paused_state);
                } else {
                    *retention_guard = None;
                }
            }
        }
    }

    paused_candidates.extend(browser_paused);
    let selected = select_best_candidate(browser_playing, paused_candidates);

    if selected.source_app != MediaSourceApp::Unknown {
        if let Ok(mut guard) = LAST_DETECTED_APP.lock() {
            *guard = selected.source_app.clone();
        }
    }

    selected
}

/// Despacha la consulta según el motor del navegador (Chromium, Safari o Gecko).
fn fetch_from_browser(spec: &BrowserSpec, coreaudio_active: bool) -> Option<MediaState> {
    match spec.engine {
        BrowserEngine::Chromium => fetch_from_chromium_browser(spec, coreaudio_active),
        BrowserEngine::Safari => fetch_from_safari(spec, coreaudio_active),
        BrowserEngine::Gecko => fetch_from_gecko_browser(spec, coreaudio_active),
    }
}

/// Adaptador AppleScript unificado para todos los navegadores Chromium (Chrome, Brave, Arc, Edge, Opera, Vivaldi, Chromium).
/// - Intenta leer estado real con JS si el usuario habilitó Apple Events JS.
/// - Cuando `coreaudio_active == true`, funciona en CUALQUIER sitio web sin requerir JS:
///   prioriza pestañas con plataformas multimedia conocidas y usa la pestaña activa como fallback.
/// - Si AppleScript falla (ej. permiso de Automatización denegado), cae al título de ventana vía CoreGraphics.
fn fetch_from_chromium_browser(spec: &BrowserSpec, coreaudio_active: bool) -> Option<MediaState> {
    let audio_flag = if coreaudio_active { "true" } else { "false" };
    let script = format!(
        r#"
    set coreAudioActive to {audio_flag}
    try
        tell application "{app}"
            if (count of windows) is 0 then return "NONE"

            set mediaMatch to ""
            set pausedCandidate to ""
            set activeMediaMatch to ""

            -- 1. Verificar primero la pestaña activa de la ventana frontal
            try
                set curTab to active tab of front window
                set cu to URL of curTab
                set ct to title of curTab
                try
                    set jsState to (tell curTab to execute javascript "
                        var v = document.querySelector('video') || document.querySelector('audio');
                        (v && !v.paused) ? 'playing' : (v ? 'paused' : 'none');
                    ")
                    if jsState is "playing" then
                        set curTime to 0
                        set totalDur to 0
                        try
                            set curTime to (tell curTab to execute javascript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.currentTime) : 0;") as integer
                            set totalDur to (tell curTab to execute javascript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.duration) : 0;") as integer
                        end try
                        return ("{id}§playing§" & ct & "§Web§" & curTime & "§" & totalDur & "§" & cu)
                    end if
                end try
                if cu contains "youtube.com" or cu contains "youtu.be" or cu contains "music.youtube.com" or cu contains "soundcloud.com" or cu contains "open.spotify.com" or cu contains "music.apple.com" or cu contains "twitch.tv" or cu contains "kick.com" or cu contains "netflix.com" or cu contains "disneyplus.com" or cu contains "primevideo.com" or cu contains "max.com" or cu contains "vimeo.com" or cu contains "udemy.com" or cu contains "coursera.org" or cu contains "platzi.com" or cu contains "deezer.com" or cu contains "tidal.com" or cu contains "bandcamp.com" or cu contains "mixcloud.com" or cu contains "dailymotion.com" or cu contains "tiktok.com" or cu contains "instagram.com" or cu contains "x.com" or cu contains "twitter.com" or cu contains "facebook.com" then
                    set activeMediaMatch to ("{id}§playing§" & ct & "§Web§0§0§" & cu)
                end if
            end try

            -- 2. Revisar todas las pestañas buscando reproducción activa (JS o plataforma multimedia conocida)
            repeat with w in windows
                repeat with t in tabs of w
                    set u to URL of t
                    set tt to title of t
                    try
                        set jsState to (tell t to execute javascript "
                            var v = document.querySelector('video') || document.querySelector('audio');
                            (v && !v.paused) ? 'playing' : (v ? 'paused' : 'none');
                        ")
                        if jsState is "playing" then
                            set curTime to 0
                            set totalDur to 0
                            try
                                set curTime to (tell t to execute javascript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.currentTime) : 0;") as integer
                                set totalDur to (tell t to execute javascript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.duration) : 0;") as integer
                            end try
                            return ("{id}§playing§" & tt & "§Web§" & curTime & "§" & totalDur & "§" & u)
                        else if jsState is "paused" and pausedCandidate is "" then
                            set pausedCandidate to ("{id}§paused§" & tt & "§Web§0§0§" & u)
                        end if
                    end try

                    if mediaMatch is "" then
                        if u contains "youtube.com" or u contains "youtu.be" or u contains "music.youtube.com" or u contains "soundcloud.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "twitch.tv" or u contains "kick.com" or u contains "netflix.com" or u contains "disneyplus.com" or u contains "primevideo.com" or u contains "max.com" or u contains "vimeo.com" or u contains "udemy.com" or u contains "coursera.org" or u contains "platzi.com" or u contains "deezer.com" or u contains "tidal.com" or u contains "bandcamp.com" or u contains "mixcloud.com" or u contains "dailymotion.com" or u contains "tiktok.com" or u contains "instagram.com" or u contains "x.com" or u contains "twitter.com" or u contains "facebook.com" then
                            set mediaMatch to ("{id}§playing§" & tt & "§Web§0§0§" & u)
                        end if
                    end if
                end repeat
            end repeat

            -- 3. Si CoreAudio confirma audio activo (o en macOS <14.2 si hubo coincidencia multimedia)
            if coreAudioActive then
                if activeMediaMatch is not "" then return activeMediaMatch
                if mediaMatch is not "" then return mediaMatch
                -- Fallback universal: cualquier sitio web en la pestaña activa del navegador que emite audio
                try
                    set curTab to active tab of front window
                    set cu to URL of curTab
                    set ct to title of curTab
                    if ct is not "" and cu does not start with "chrome://" and cu does not start with "brave://" and cu does not start with "edge://" and cu does not start with "about:" then
                        return ("{id}§playing§" & ct & "§Web§0§0§" & cu)
                    end if
                end try
            else
                if pausedCandidate is not "" then return pausedCandidate
                if activeMediaMatch is not "" then return activeMediaMatch
                if mediaMatch is not "" then return mediaMatch
            end if
        end tell
    end try
    return "NONE"
    "#,
        audio_flag = audio_flag,
        app = spec.applescript_app,
        id = spec.id
    );

    if let Some(state) = parse_browser_media_output(&script, spec) {
        return Some(state);
    }

    // Fallback silencioso si AppleScript fue denegado pero CoreAudio confirma audio activo
    if coreaudio_active {
        return build_window_title_fallback_state(spec);
    }

    None
}

/// Consulta para Safari respetando el estado real de audio (sin bloquear a otros navegadores cuando está inactivo).
fn fetch_from_safari(spec: &BrowserSpec, coreaudio_active: bool) -> Option<MediaState> {
    let audio_flag = if coreaudio_active { "true" } else { "false" };
    let script = format!(
        r#"
    set coreAudioActive to {audio_flag}
    try
        tell application "Safari"
            if (count of windows) is 0 then return "NONE"

            set mediaMatch to ""
            set pausedCandidate to ""
            set activeMediaMatch to ""

            -- 1. Revisar pestaña activa de la ventana frontal
            try
                set curTab to current tab of front window
                set u to URL of curTab
                set tt to name of curTab
                try
                    set isPlaying to (do JavaScript "
                        var v = document.querySelector('video') || document.querySelector('audio');
                        (v && !v.paused) ? 'playing' : (v ? 'paused' : 'none');
                    " in curTab)
                    if isPlaying is "playing" then
                        set curTime to 0
                        set totalDur to 0
                        try
                            set curTime to (do JavaScript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.currentTime) : 0;" in curTab) as integer
                            set totalDur to (do JavaScript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.duration) : 0;" in curTab) as integer
                        end try
                        return ("safari§playing§" & tt & "§Safari§" & curTime & "§" & totalDur & "§" & u)
                    end if
                end try
                if u contains "youtube.com" or u contains "youtu.be" or u contains "music.youtube.com" or u contains "soundcloud.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "twitch.tv" or u contains "kick.com" or u contains "netflix.com" or u contains "disneyplus.com" or u contains "primevideo.com" or u contains "vimeo.com" or u contains "udemy.com" then
                    set activeMediaMatch to ("safari§playing§" & tt & "§Safari§0§0§" & u)
                end if
            end try

            -- 2. Buscar en todas las pestañas de todas las ventanas
            repeat with w in windows
                repeat with t in tabs of w
                    set u to URL of t
                    set tt to name of t
                    try
                        set isPlaying to (do JavaScript "
                            var v = document.querySelector('video') || document.querySelector('audio');
                            (v && !v.paused) ? 'playing' : (v ? 'paused' : 'none');
                        " in t)
                        if isPlaying is "playing" then
                            set curTime to 0
                            set totalDur to 0
                            try
                                set curTime to (do JavaScript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.currentTime) : 0;" in t) as integer
                                set totalDur to (do JavaScript "var v = document.querySelector('video') || document.querySelector('audio'); v ? Math.floor(v.duration) : 0;" in t) as integer
                            end try
                            return ("safari§playing§" & tt & "§Safari§" & curTime & "§" & totalDur & "§" & u)
                        else if isPlaying is "paused" and pausedCandidate is "" then
                            set pausedCandidate to ("safari§paused§" & tt & "§Safari§0§0§" & u)
                        end if
                    end try
                    if mediaMatch is "" then
                        if u contains "youtube.com" or u contains "youtu.be" or u contains "music.youtube.com" or u contains "soundcloud.com" or u contains "open.spotify.com" or u contains "music.apple.com" or u contains "twitch.tv" or u contains "kick.com" or u contains "netflix.com" or u contains "disneyplus.com" or u contains "primevideo.com" or u contains "vimeo.com" or u contains "udemy.com" then
                            set mediaMatch to ("safari§playing§" & tt & "§Safari§0§0§" & u)
                        end if
                    end if
                end repeat
            end repeat

            -- 3. Solo usar pestaña activa genérica cuando CoreAudio confirma que Safari SÍ está emitiendo audio
            if coreAudioActive then
                if activeMediaMatch is not "" then return activeMediaMatch
                if mediaMatch is not "" then return mediaMatch
                try
                    set curTab to current tab of front window
                    set u to URL of curTab
                    set tt to name of curTab
                    if tt is not "" and tt is not "Página principal" and tt is not "Start Page" and tt is not "Favoritos" and u is not "" then
                        return ("safari§playing§" & tt & "§Safari§0§0§" & u)
                    end if
                end try
            else
                if pausedCandidate is not "" then return pausedCandidate
                if activeMediaMatch is not "" then return activeMediaMatch
                if mediaMatch is not "" then return mediaMatch
            end if
        end tell
    end try
    return "NONE"
    "#,
        audio_flag = audio_flag
    );

    if let Some(state) = parse_browser_media_output(&script, spec) {
        return Some(state);
    }

    if coreaudio_active {
        return build_window_title_fallback_state(spec);
    }

    None
}

/// Consulta para navegadores Gecko (Firefox y Zen Browser) basada en CoreAudio + título de ventana CoreGraphics.
fn fetch_from_gecko_browser(spec: &BrowserSpec, coreaudio_active: bool) -> Option<MediaState> {
    if !coreaudio_active {
        return None;
    }
    build_window_title_fallback_state(spec)
}

fn build_window_title_fallback_state(spec: &BrowserSpec) -> Option<MediaState> {
    let raw_title = get_window_title_for_owner_names(spec.owner_names)
        .unwrap_or_else(|| format!("Audio de {}", spec.display_name));
    let (mut title, mut artist) = clean_media_title(&raw_title);
    if title.is_empty() || title.eq_ignore_ascii_case(spec.display_name) {
        title = format!("Audio de {}", spec.display_name);
    }
    if artist.is_empty() || artist == "Desconocido" {
        artist = spec.display_name.to_string();
    }

    Some(MediaState {
        title,
        artist,
        status: PlaybackStatus::Playing,
        source_app: spec.source_app.clone(),
        thumbnail_base64: None,
        accent_color: spec.accent_color.to_string(),
        position_seconds: 0,
        duration_seconds: 0,
    })
}

/// Consulta segura para Spotify (solo si el proceso ya existe)
fn fetch_from_spotify() -> Option<MediaState> {
    let script = r#"
    try
        tell application "Spotify"
            set pState to player state as string
            if pState is "playing" or pState is "paused" then
                set trackName to name of current track
                set trackArtist to artist of current track
                set trackPos to player position as integer
                set trackDur to ((duration of current track) / 1000) as integer
                set artUrl to ""
                try
                    set artUrl to artwork url of current track
                end try
                return "Spotify§" & pState & "§" & trackName & "§" & trackArtist & "§" & trackPos & "§" & trackDur & "§" & artUrl
            end if
        end tell
    end try
    return "NONE"
    "#;

    parse_applescript_output(script, MediaSourceApp::Spotify, "#1DB954")
}

/// Consulta para Apple Music defensiva (resistente a radios, streams y pistas sin metadatos completos)
fn fetch_from_apple_music() -> Option<MediaState> {
    let script = r#"
    try
        tell application "Music"
            set pState to (player state as string)
            if pState is "playing" or pState is "paused" then
                set trackName to ""
                set trackArtist to ""
                set trackPos to 0
                set trackDur to 0
                try
                    set trackName to name of current track
                end try
                try
                    set trackArtist to artist of current track
                end try
                try
                    set trackPos to player position as integer
                end try
                try
                    set trackDur to duration of current track as integer
                end try
                if trackName is not "" then
                    return "Music§" & pState & "§" & trackName & "§" & trackArtist & "§" & trackPos & "§" & trackDur & "§"
                end if
            end if
        end tell
    end try
    return "NONE"
    "#;

    parse_applescript_output(script, MediaSourceApp::AppleMusic, "#1A1A1A")
}

fn parse_browser_media_output(script: &str, spec: &BrowserSpec) -> Option<MediaState> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text == "NONE" || text.is_empty() {
        return None;
    }

    let parts: Vec<&str> = text.split('§').collect();
    if parts.len() < 7 {
        return None;
    }

    let raw_status = parts[1].to_lowercase();
    let raw_title = parts[2].to_string();
    let pos: u32 = parts[4].parse().unwrap_or(0);
    let dur: u32 = parts[5].parse().unwrap_or(0);
    let media_url = parts[6].trim().to_string();

    let status = if raw_status.contains("play") {
        PlaybackStatus::Playing
    } else {
        PlaybackStatus::Paused
    };

    let (mut title, mut artist) = clean_media_title(&raw_title);

    let mut source_app = spec.source_app.clone();
    let mut accent_color = spec.accent_color.to_string();
    let mut thumbnail_url: Option<String> = None;

    if spec.source_app == MediaSourceApp::Safari {
        source_app = MediaSourceApp::Safari;
        accent_color = "#007AFF".to_string();
        artist = "Safari".to_string();
        if title.is_empty()
            || title == "Safari"
            || title == "Página principal"
            || title == "Untitled"
            || title == "Desconocido"
        {
            title = "Audio de Safari".to_string();
        }
    } else if media_url.contains("youtube.com") || media_url.contains("youtu.be") {
        source_app = MediaSourceApp::YouTube;
        accent_color = "#EF4444".to_string();
        if artist == "Desconocido" || artist.is_empty() {
            artist = "YouTube".to_string();
        }
        if let Some(video_id) = extract_youtube_video_id(&media_url) {
            thumbnail_url = Some(format!(
                "https://img.youtube.com/vi/{}/hqdefault.jpg",
                video_id
            ));
        }
    } else if media_url.contains("spotify.com") {
        source_app = MediaSourceApp::Spotify;
        accent_color = "#1DB954".to_string();
        if artist == "Desconocido" || artist.is_empty() {
            artist = "Spotify Web".to_string();
        }
    } else if media_url.contains("udemy.com") {
        source_app = MediaSourceApp::Udemy;
        accent_color = "#A435F0".to_string();
        if artist == "Desconocido" || artist.is_empty() {
            artist = "Udemy".to_string();
        }
    } else if media_url.contains("soundcloud.com") {
        accent_color = "#FF5500".to_string();
        if artist == "Desconocido" || artist.is_empty() {
            artist = "SoundCloud".to_string();
        }
    } else if artist == "Desconocido" || artist.is_empty() {
        artist = spec.display_name.to_string();
    }

    if title.is_empty() {
        title = format!("Audio de {}", spec.display_name);
    }

    let track_key = format!("{}___{}", title, artist);
    let mut thumbnail_base64: Option<String> = None;

    {
        if let Ok(guard) = ART_CACHE.lock() {
            if let Some(cached) = &*guard {
                if cached.key == track_key {
                    thumbnail_base64 = cached.base64_data.clone();
                }
            }
        }
    }

    if thumbnail_base64.is_none() {
        if let Some(thumb_url) = thumbnail_url {
            if let Ok(curl_res) = Command::new("curl")
                .arg("-s")
                .arg("-m")
                .arg("2")
                .arg(&thumb_url)
                .output()
            {
                if curl_res.status.success() && !curl_res.stdout.is_empty() {
                    let bytes = curl_res.stdout;
                    let mime = if bytes.starts_with(&[137, 80, 78, 71]) {
                        "image/png"
                    } else {
                        "image/jpeg"
                    };
                    let uri = format!("data:{};base64,{}", mime, BASE64.encode(&bytes));
                    thumbnail_base64 = Some(uri.clone());

                    if let Ok(mut guard) = ART_CACHE.lock() {
                        *guard = Some(CachedTrackArt {
                            key: track_key,
                            base64_data: Some(uri),
                        });
                    }
                }
            }
        }
    }

    Some(MediaState {
        title,
        artist,
        status,
        source_app,
        thumbnail_base64,
        accent_color,
        position_seconds: pos,
        duration_seconds: dur,
    })
}

fn parse_applescript_output(script: &str, app: MediaSourceApp, color: &str) -> Option<MediaState> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text == "NONE" || text.is_empty() {
        return None;
    }

    let parts: Vec<&str> = text.split('§').collect();
    if parts.len() < 6 {
        return None;
    }

    let raw_status = parts[1].to_lowercase();
    let title = parts[2].to_string();
    let artist = parts[3].to_string();
    let pos: u32 = parts[4].parse().unwrap_or(0);
    let dur: u32 = parts[5].parse().unwrap_or(0);
    let art_url = if parts.len() > 6 { parts[6].trim() } else { "" };

    let status = if raw_status.contains("play") {
        PlaybackStatus::Playing
    } else {
        PlaybackStatus::Paused
    };

    let track_key = format!("{}___{}", title, artist);
    let mut thumbnail_base64: Option<String> = None;

    {
        if let Ok(guard) = ART_CACHE.lock() {
            if let Some(cached) = &*guard {
                if cached.key == track_key {
                    thumbnail_base64 = cached.base64_data.clone();
                }
            }
        }
    }

    if thumbnail_base64.is_none() && !art_url.is_empty() && art_url.starts_with("http") {
        if let Ok(curl_output) = Command::new("curl")
            .arg("-s")
            .arg("-m")
            .arg("2")
            .arg(art_url)
            .output()
        {
            if curl_output.status.success() && !curl_output.stdout.is_empty() {
                let bytes = curl_output.stdout;
                let mime = if bytes.starts_with(&[137, 80, 78, 71]) {
                    "image/png"
                } else {
                    "image/jpeg"
                };
                let uri = format!("data:{};base64,{}", mime, BASE64.encode(&bytes));
                thumbnail_base64 = Some(uri.clone());

                if let Ok(mut guard) = ART_CACHE.lock() {
                    *guard = Some(CachedTrackArt {
                        key: track_key,
                        base64_data: Some(uri),
                    });
                }
            }
        }
    }

    Some(MediaState {
        title,
        artist,
        status,
        source_app: app,
        thumbnail_base64,
        accent_color: color.to_string(),
        position_seconds: pos,
        duration_seconds: dur,
    })
}

/// Extrae y limpia el Título y el Artista desde el título de la pestaña o ventana del navegador
fn clean_media_title(raw: &str) -> (String, String) {
    let mut clean = raw.trim().to_string();

    // Eliminar contadores de notificación al inicio, ej: "(1) ", "(3518) "
    if let Some(idx) = clean.find(") ") {
        if clean.starts_with('(')
            && clean[1..idx]
                .chars()
                .all(|c| c.is_ascii_digit() || c == '+')
        {
            clean = clean[idx + 2..].trim().to_string();
        }
    }

    // Eliminar sufijos de navegadores (ordenados para limpiar primero el navegador y luego la plataforma)
    for browser_suffix in &[
        " — Mozilla Firefox",
        " - Mozilla Firefox",
        " — Zen Browser",
        " - Zen Browser",
        " - Google Chrome",
        " - Google Chrome Canary",
        " - Brave",
        " - Microsoft Edge",
        " - Opera",
        " - Vivaldi",
        " - Safari",
    ] {
        if let Some(idx) = clean.rfind(browser_suffix) {
            clean.truncate(idx);
        }
    }

    // Eliminar sufijos comunes de plataformas web
    for suffix in &[
        " - YouTube",
        " - YouTube Music",
        " | SoundCloud",
        " | Spotify",
        " - Twitch",
        " | Kick",
        " | Netflix",
        " | Udemy",
        " - Vimeo",
        " - Deezer",
        " | TIDAL",
    ] {
        if let Some(idx) = clean.rfind(suffix) {
            clean.truncate(idx);
        }
    }

    // Eliminar etiquetas de video oficial
    for tag in &[
        "(Official Music Video)",
        "(Official Video)",
        "(Video Oficial)",
        "(Official Audio)",
        "(Audio Oficial)",
        "(Visualizer)",
        "(Lyric Video)",
        "[Official Music Video]",
        "[Official Video]",
    ] {
        clean = clean.replace(tag, "");
    }

    let clean_trimmed = clean.trim();

    // Separar "Artista - Título" si contiene un guion divisor
    if let Some((left, right)) = clean_trimmed.split_once(" - ") {
        (right.trim().to_string(), left.trim().to_string())
    } else {
        (clean_trimmed.to_string(), "Desconocido".to_string())
    }
}

/// Extrae el ID del video de YouTube a partir de una URL
fn extract_youtube_video_id(url: &str) -> Option<String> {
    if let Some(pos) = url.find("v=") {
        let after_v = &url[pos + 2..];
        let id: String = after_v
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    } else if let Some(pos) = url.find("youtu.be/") {
        let after = &url[pos + 9..];
        let id: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    None
}

// ============================================================================
// Controles de reproducción en macOS (Spotify, Apple Music, Todos los navegadores + Media Keys)
// ============================================================================

fn is_browser_source_app(app: &MediaSourceApp) -> bool {
    matches!(
        app,
        MediaSourceApp::YouTube
            | MediaSourceApp::Chrome
            | MediaSourceApp::Safari
            | MediaSourceApp::Brave
            | MediaSourceApp::Arc
            | MediaSourceApp::Edge
            | MediaSourceApp::Firefox
            | MediaSourceApp::Opera
            | MediaSourceApp::Vivaldi
            | MediaSourceApp::Udemy
    )
}

fn any_browser_running() -> bool {
    BROWSER_REGISTRY.iter().any(is_browser_running)
}

fn resolve_target_browser() -> Option<&'static BrowserSpec> {
    let active_id = LAST_ACTIVE_BROWSER
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    if !active_id.is_empty() {
        if let Some(spec) = find_browser_by_id(&active_id) {
            if is_browser_running(spec) {
                return Some(spec);
            }
        }
    }
    BROWSER_REGISTRY.iter().find(|spec| is_browser_running(spec))
}

fn run_browser_js_action(spec: &BrowserSpec, js_code: &str) -> bool {
    if spec.engine == BrowserEngine::Gecko {
        return false;
    }

    let script = match spec.engine {
        BrowserEngine::Safari => format!(
            r#"
            try
                tell application "Safari"
                    if (count of windows) is 0 then return "ERR"
                    try
                        set curTab to current tab of front window
                        set res to (do JavaScript "{js}" in curTab)
                        if res is "OK" then return "OK"
                    end try
                    repeat with w in windows
                        repeat with t in tabs of w
                            try
                                set res to (do JavaScript "{js}" in t)
                                if res is "OK" then return "OK"
                            end try
                        end repeat
                    end repeat
                end tell
            end try
            return "ERR"
            "#,
            js = js_code
        ),
        BrowserEngine::Chromium => format!(
            r#"
            try
                tell application "{app}"
                    if (count of windows) is 0 then return "ERR"
                    try
                        set curTab to active tab of front window
                        set res to (tell curTab to execute javascript "{js}")
                        if res is "OK" then return "OK"
                    end try
                    repeat with w in windows
                        repeat with t in tabs of w
                            try
                                set res to (tell t to execute javascript "{js}")
                                if res is "OK" then return "OK"
                            end try
                        end repeat
                    end repeat
                end tell
            end try
            return "ERR"
            "#,
            app = spec.applescript_app,
            js = js_code
        ),
        BrowserEngine::Gecko => return false,
    };

    Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "OK")
        .unwrap_or(false)
}

/// Envía Play/Pause universal e inteligente en macOS (solo a apps en ejecución)
pub fn send_play_pause_macos() {
    let spotify_running = is_app_running("Spotify");
    let music_running = is_app_running("Music");
    let browsers_running = any_browser_running();

    if !spotify_running && !music_running && !browsers_running {
        return;
    }

    let app = LAST_DETECTED_APP
        .lock()
        .map(|g| g.clone())
        .unwrap_or(MediaSourceApp::Unknown);

    match app {
        MediaSourceApp::Spotify if spotify_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Spotify" to playpause
                end try"#)
                .output();
            return;
        }
        MediaSourceApp::AppleMusic | MediaSourceApp::MediaPlayer if music_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Music" to playpause
                end try"#)
                .output();
            return;
        }
        ref src if is_browser_source_app(src) && browsers_running => {
            let js = "var btn = document.querySelector('.ytp-play-button'); if (btn) { btn.click(); 'OK'; } else { var v = document.querySelector('video') || document.querySelector('audio'); if (v) { v.paused ? v.play() : v.pause(); 'OK'; } else { 'NO'; } }";
            let handled = resolve_target_browser()
                .map(|spec| run_browser_js_action(spec, js))
                .unwrap_or(false);
            if !handled {
                let _ = send_macos_media_key(NX_KEYTYPE_PLAY);
            }
            return;
        }
        _ => {}
    }

    if spotify_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Spotify" to playpause
            end try"#)
            .output();
    } else if music_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Music" to playpause
            end try"#)
            .output();
    } else if browsers_running {
        let _ = send_macos_media_key(NX_KEYTYPE_PLAY);
    }
}

/// Envía Siguiente pista en macOS (solo a apps en ejecución)
pub fn send_next_macos() {
    let spotify_running = is_app_running("Spotify");
    let music_running = is_app_running("Music");
    let browsers_running = any_browser_running();

    if !spotify_running && !music_running && !browsers_running {
        return;
    }

    let app = LAST_DETECTED_APP
        .lock()
        .map(|g| g.clone())
        .unwrap_or(MediaSourceApp::Unknown);

    match app {
        MediaSourceApp::Spotify if spotify_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Spotify" to next track
                end try"#)
                .output();
            return;
        }
        MediaSourceApp::AppleMusic | MediaSourceApp::MediaPlayer if music_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Music" to next track
                end try"#)
                .output();
            return;
        }
        ref src if is_browser_source_app(src) && browsers_running => {
            let js = "var nextBtn = document.querySelector('.ytp-next-button'); if (nextBtn) { nextBtn.click(); 'OK'; } else { 'NO'; }";
            let handled = resolve_target_browser()
                .map(|spec| run_browser_js_action(spec, js))
                .unwrap_or(false);
            if !handled {
                let _ = send_macos_media_key(NX_KEYTYPE_NEXT);
            }
            return;
        }
        _ => {}
    }

    if spotify_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Spotify" to next track
            end try"#)
            .output();
    } else if music_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Music" to next track
            end try"#)
            .output();
    } else if browsers_running {
        let _ = send_macos_media_key(NX_KEYTYPE_NEXT);
    }
}

/// Envía Pista anterior en macOS (solo a apps en ejecución)
pub fn send_previous_macos() {
    let spotify_running = is_app_running("Spotify");
    let music_running = is_app_running("Music");
    let browsers_running = any_browser_running();

    if !spotify_running && !music_running && !browsers_running {
        return;
    }

    let app = LAST_DETECTED_APP
        .lock()
        .map(|g| g.clone())
        .unwrap_or(MediaSourceApp::Unknown);

    match app {
        MediaSourceApp::Spotify if spotify_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Spotify" to previous track
                end try"#)
                .output();
            return;
        }
        MediaSourceApp::AppleMusic | MediaSourceApp::MediaPlayer if music_running => {
            let _ = Command::new("osascript")
                .arg("-e")
                .arg(r#"try
                    tell application "Music" to previous track
                end try"#)
                .output();
            return;
        }
        ref src if is_browser_source_app(src) && browsers_running => {
            let js = "var prevBtn = document.querySelector('.ytp-prev-button'); if (prevBtn) { prevBtn.click(); 'OK'; } else { var v = document.querySelector('video') || document.querySelector('audio'); if (v) { v.currentTime = 0; 'OK'; } else { 'NO'; } }";
            let handled = resolve_target_browser()
                .map(|spec| run_browser_js_action(spec, js))
                .unwrap_or(false);
            if !handled {
                let _ = send_macos_media_key(NX_KEYTYPE_PREVIOUS);
            }
            return;
        }
        _ => {}
    }

    if spotify_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Spotify" to previous track
            end try"#)
            .output();
    } else if music_running {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(r#"try
                tell application "Music" to previous track
            end try"#)
            .output();
    } else if browsers_running {
        let _ = send_macos_media_key(NX_KEYTYPE_PREVIOUS);
    }
}

/// Envía Seek a posición en segundos en macOS (solo a apps en ejecución)
pub fn send_seek_macos(seconds: f64) {
    let sec_int = seconds.max(0.0) as u32;
    let spotify_running = is_app_running("Spotify");
    let music_running = is_app_running("Music");
    let browsers_running = any_browser_running();

    if !spotify_running && !music_running && !browsers_running {
        return;
    }

    let app = LAST_DETECTED_APP
        .lock()
        .map(|g| g.clone())
        .unwrap_or(MediaSourceApp::Unknown);

    match app {
        MediaSourceApp::Spotify if spotify_running => {
            let script = format!(
                r#"try
                    tell application "Spotify" to set player position to {}
                end try"#,
                sec_int
            );
            let _ = Command::new("osascript").arg("-e").arg(&script).output();
        }
        MediaSourceApp::AppleMusic | MediaSourceApp::MediaPlayer if music_running => {
            let script = format!(
                r#"try
                    tell application "Music" to set player position to {}
                end try"#,
                sec_int
            );
            let _ = Command::new("osascript").arg("-e").arg(&script).output();
        }
        ref src if is_browser_source_app(src) && browsers_running => {
            let js = format!(
                "var v = document.querySelector('video') || document.querySelector('audio'); if (v) {{ v.currentTime = {}; 'OK'; }} else {{ 'NO'; }}",
                sec_int
            );
            if let Some(spec) = resolve_target_browser() {
                let _ = run_browser_js_action(spec, &js);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_browser_bundle_ids_handles_main_and_helper_processes() {
        assert_eq!(
            match_browser_by_bundle_id("com.google.Chrome.helper.renderer").map(|b| b.id),
            Some("chrome")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.google.Chrome.canary.helper").map(|b| b.id),
            Some("chrome-canary")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.brave.Browser.helper").map(|b| b.id),
            Some("brave")
        );
        assert_eq!(
            match_browser_by_bundle_id("company.thebrowser.Browser.helper").map(|b| b.id),
            Some("arc")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.microsoft.edgemac.helper").map(|b| b.id),
            Some("edge")
        );
        assert_eq!(
            match_browser_by_bundle_id("org.mozilla.firefox").map(|b| b.id),
            Some("firefox")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.apple.WebKit.GPU").map(|b| b.id),
            Some("safari")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.operasoftware.Opera.helper").map(|b| b.id),
            Some("opera")
        );
        assert_eq!(
            match_browser_by_bundle_id("com.vivaldi.Vivaldi.helper").map(|b| b.id),
            Some("vivaldi")
        );
        assert_eq!(
            match_browser_by_bundle_id("app.zen-browser.zen").map(|b| b.id),
            Some("zen")
        );
        assert_eq!(match_browser_by_bundle_id("com.apple.finder"), None);
    }

    #[test]
    fn clean_media_title_strips_browser_and_platform_suffixes() {
        let (title, artist) =
            clean_media_title("Daft Punk - Instant Crush (Official Video) - YouTube — Mozilla Firefox");
        assert_eq!(title, "Instant Crush");
        assert_eq!(artist, "Daft Punk");

        let (title2, artist2) = clean_media_title("(2) Lo-Fi Beats - YouTube - Google Chrome");
        assert_eq!(title2, "Lo-Fi Beats");
        assert_eq!(artist2, "Desconocido");

        let (title3, artist3) = clean_media_title("Podcast Episode 42 - Zen Browser");
        assert_eq!(title3, "Podcast Episode 42");
        assert_eq!(artist3, "Desconocido");
    }

    #[test]
    fn select_best_candidate_prefers_playing_chrome_over_paused_safari() {
        let playing_chrome = MediaState {
            title: "Bohemian Rhapsody".to_string(),
            artist: "Queen".to_string(),
            status: PlaybackStatus::Playing,
            source_app: MediaSourceApp::Chrome,
            thumbnail_base64: None,
            accent_color: "#4285F4".to_string(),
            position_seconds: 12,
            duration_seconds: 354,
        };
        let paused_safari = MediaState {
            title: "Idle Tab".to_string(),
            artist: "Safari".to_string(),
            status: PlaybackStatus::Paused,
            source_app: MediaSourceApp::Safari,
            thumbnail_base64: None,
            accent_color: "#007AFF".to_string(),
            position_seconds: 0,
            duration_seconds: 0,
        };

        let winner = select_best_candidate(vec![playing_chrome.clone()], vec![paused_safari]);
        assert_eq!(winner.source_app, MediaSourceApp::Chrome);
        assert_eq!(winner.status, PlaybackStatus::Playing);
        assert_eq!(winner.title, "Bohemian Rhapsody");
    }

    #[test]
    fn browser_has_active_audio_matches_chrome_helper_without_matching_safari() {
        let snapshot = CoreAudioSnapshot {
            supported: true,
            processes: vec![ActiveAudioProcess {
                bundle_id: "com.google.Chrome.helper".to_string(),
            }],
        };

        let chrome = find_browser_by_id("chrome").unwrap();
        let safari = find_browser_by_id("safari").unwrap();

        assert!(browser_has_active_audio(chrome, &snapshot));
        assert!(!browser_has_active_audio(safari, &snapshot));
    }

    #[test]
    fn coreaudio_query_runs_without_crashing() {
        let snapshot = query_active_audio_processes();
        // En macOS 14.2+ debe responder sin panic y marcar supported=true
        let _ = snapshot.processes.len();
    }
}
