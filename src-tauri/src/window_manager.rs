use crate::settings::{current_platform_name, AppSettings, EffectiveSettingsPayload};
use serde::{Deserialize, Serialize};
use tauri::menu::{ContextMenu, Menu, MenuItem};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, Window};

#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "windows")]
use std::sync::Mutex as StdMutex;
#[cfg(target_os = "windows")]
use tauri::PhysicalSize;

pub const NORMAL_WINDOW_WIDTH: f64 = 330.0;
pub const NORMAL_WINDOW_HEIGHT: f64 = 86.0;
pub const NORMAL_CARD_WIDTH: f64 = 308.0;
pub const NORMAL_CARD_HEIGHT: u32 = 70;
pub const COMPACT_WINDOW_WIDTH: f64 = 276.0;
pub const MACOS_MINI_WIDTH: f64 = 222.0;
pub const MACOS_MINI_HEIGHT: u32 = 42;
pub const WINDOWS_EMBEDDED_WIDTH: f64 = 196.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct WinRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub logical_height: u32,
}

/// Calcula las coordenadas físicas y altura lógica del reproductor embebido en Windows,
/// soportando barra de tareas en borde superior o inferior y tamaños pequeño/estándar/grande.
pub fn compute_windows_embedded_geometry(
    rc_monitor: WinRect,
    rc_work: WinRect,
    taskbar_hwnd_rect: Option<WinRect>,
    tray_notify_rect: Option<WinRect>,
    left_safe_x: Option<i32>,
    is_primary: bool,
    side: &str,
    scale: f64,
) -> EmbeddedGeometry {
    let safe_scale = if scale.is_finite() && scale > 0.25 {
        scale
    } else {
        1.0
    };

    let min_h = (26.0 * safe_scale).round() as i32;
    let max_h = (96.0 * safe_scale).round() as i32;
    let default_h = (48.0 * safe_scale).round() as i32;

    let top_bar = rc_work.top - rc_monitor.top;
    let bottom_bar = rc_monitor.bottom - rc_work.bottom;

    let (bar_top, bar_h) = if top_bar >= min_h && top_bar <= max_h {
        // Barra de tareas nativa en la parte superior
        (rc_monitor.top, top_bar)
    } else if bottom_bar >= min_h && bottom_bar <= max_h {
        // Barra de tareas en la parte inferior
        (rc_work.bottom, bottom_bar)
    } else if let Some(tb) = taskbar_hwnd_rect {
        let h = tb.bottom - tb.top;
        if h >= min_h && h <= max_h {
            (tb.top, h)
        } else {
            (rc_monitor.bottom - default_h, default_h)
        }
    } else {
        (rc_monitor.bottom - default_h, default_h)
    };

    // Pequeño inset vertical para quedar limpiamente DENTRO de la franja de la barra
    let inset_v = (2.0 * safe_scale).round() as i32;
    let height_phys = (bar_h - inset_v * 2).max((24.0 * safe_scale).round() as i32);
    let y_phys = bar_top + (bar_h - height_phys) / 2;

    let width_phys = (WINDOWS_EMBEDDED_WIDTH * safe_scale).round() as i32;
    let margin_phys = (10.0 * safe_scale).round() as i32;

    let right_anchor_x = if is_primary {
        if let Some(tray) = tray_notify_rect {
            let valid_tray = tray.right > tray.left
                && tray.left > rc_monitor.left
                && tray.right <= rc_monitor.right + 4;
            if valid_tray {
                (tray.left - width_phys - margin_phys).max(rc_monitor.left + margin_phys)
            } else {
                (rc_monitor.right - width_phys - (170.0 * safe_scale).round() as i32)
                    .max(rc_monitor.left + margin_phys)
            }
        } else {
            (rc_monitor.right - width_phys - (170.0 * safe_scale).round() as i32)
                .max(rc_monitor.left + margin_phys)
        }
    } else {
        (rc_monitor.right - width_phys - (92.0 * safe_scale).round() as i32)
            .max(rc_monitor.left + margin_phys)
    };

    let x_phys = if side == "left" {
        if let Some(safe_x) = left_safe_x {
            safe_x.clamp(rc_monitor.left + margin_phys, right_anchor_x.max(rc_monitor.left + margin_phys))
        } else {
            rc_monitor.left + margin_phys
        }
    } else {
        right_anchor_x
    };

    let logical_height = ((height_phys as f64) / safe_scale)
        .round()
        .clamp(24.0, 80.0) as u32;

    EmbeddedGeometry {
        x: x_phys,
        y: y_phys,
        width: width_phys.max(1) as u32,
        height: height_phys.max(1) as u32,
        logical_height,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfoDto {
    pub id: String,
    pub name: String,
    pub is_primary: bool,
    pub width: u32,
    pub height: u32,
}

#[cfg(target_os = "windows")]
static WINDOWS_EMBEDDED_ACTIVE: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
static LAST_EMBEDDED_GEOMETRY: StdMutex<Option<EmbeddedGeometry>> = StdMutex::new(None);

#[cfg(target_os = "windows")]
type Rect = WinRect;

#[cfg(target_os = "windows")]
#[repr(C)]
struct MonitorInfo {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
    fn MonitorFromPoint(pt: Point, dw_flags: u32) -> isize;
    fn GetMonitorInfoW(h_monitor: isize, lpmi: *mut MonitorInfo) -> i32;
    fn GetWindowLongW(hwnd: isize, n_index: i32) -> i32;
    fn SetWindowLongW(hwnd: isize, n_index: i32, new_long: i32) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        hwnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
    fn FindWindowExW(
        hwnd_parent: isize,
        hwnd_child_after: isize,
        lpsz_class: *const u16,
        lpsz_window: *const u16,
    ) -> isize;
    fn GetWindowRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
    fn GetForegroundWindow() -> isize;
    fn GetClassNameW(hwnd: isize, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn GetWindow(hwnd: isize, u_cmd: u32) -> isize;
}

#[cfg(target_os = "windows")]
const GW_HWNDPREV: u32 = 3;

#[cfg(target_os = "windows")]
const GWL_EXSTYLE: i32 = -20;
#[cfg(target_os = "windows")]
const WS_EX_TOOLWINDOW: i32 = 0x00000080;
#[cfg(target_os = "windows")]
const WS_EX_APPWINDOW: i32 = 0x00040000;
#[cfg(target_os = "windows")]
const HWND_TOPMOST: isize = -1;
#[cfg(target_os = "windows")]
const SWP_NOSIZE: u32 = 0x0001;
#[cfg(target_os = "windows")]
const SWP_NOMOVE: u32 = 0x0002;
#[cfg(target_os = "windows")]
const SWP_NOACTIVATE: u32 = 0x0010;
#[cfg(target_os = "windows")]
const SWP_FRAMECHANGED: u32 = 0x0020;

/// Asegura que la ventana no aparezca en la barra de tareas de Windows bajo ninguna circunstancia
pub fn apply_toolwindow_style(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        if let Ok(hwnd) = window.hwnd() {
            let hwnd_val = hwnd.0 as isize;
            unsafe {
                let ex_style = GetWindowLongW(hwnd_val, GWL_EXSTYLE);
                let new_style = (ex_style | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW;
                SetWindowLongW(hwnd_val, GWL_EXSTYLE, new_style);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

/// Reafirma el nivel HWND_TOPMOST sin robar foco (usado para el modo embebido en Windows)
#[cfg(target_os = "windows")]
pub fn reinforce_topmost_noactivate(window: &Window) {
    if let Ok(hwnd) = window.hwnd() {
        let hwnd_val = hwnd.0 as isize;
        unsafe {
            SetWindowPos(
                hwnd_val,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn get_window_class_name(hwnd: isize) -> Option<String> {
    if hwnd == 0 {
        return None;
    }
    unsafe {
        let mut buf = [0u16; 96];
        let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len <= 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

#[cfg(target_os = "windows")]
fn is_foreground_shell_surface() -> bool {
    let fg = unsafe { GetForegroundWindow() };
    let Some(class_name) = get_window_class_name(fg) else {
        return false;
    };
    matches!(
        class_name.as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "ControlCenterWindow"
    )
}

#[cfg(target_os = "windows")]
fn is_behind_taskbar(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    let mut cur = hwnd;
    for _ in 0..64 {
        let prev = unsafe { GetWindow(cur, GW_HWNDPREV) };
        if prev == 0 || prev == cur {
            break;
        }
        if let Some(cls) = get_window_class_name(prev) {
            if cls == "Shell_TrayWnd" || cls == "Shell_SecondaryTrayWnd" {
                return true;
            }
        }
        cur = prev;
    }
    false
}

/// Inicia un mantenedor reactivo de z-order y geometría para Windows cuando el modo embebido está activo
#[cfg(target_os = "windows")]
pub fn start_windows_embedded_zorder_keeper(app: AppHandle) {
    std::thread::Builder::new()
        .name("win-taskbar-zorder-keeper".to_string())
        .spawn(move || {
            let mut tick: u32 = 0;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(220));
                if !WINDOWS_EMBEDDED_ACTIVE.load(Ordering::Relaxed) {
                    tick = 0;
                    continue;
                }
                tick = tick.wrapping_add(1);

                if let Some(win) = app.get_webview_window("main") {
                    if win.is_visible().unwrap_or(false) {
                        let raw_win = win.as_ref().window();
                        let behind_bar = raw_win
                            .hwnd()
                            .map(|h| is_behind_taskbar(h.0 as isize))
                            .unwrap_or(false);

                        // Reafirmar topmost sin robar foco si la barra quedó por encima
                        // (ej. al abrir Acciones Rápidas, Notificaciones, Menú Inicio o tray overflow)
                        if behind_bar || is_foreground_shell_surface() || tick % 6 == 0 {
                            reinforce_topmost_noactivate(&raw_win);
                        }
                    }
                }

                // Cada ~2.2s comprobar si cambió la posición o tamaño de la barra de tareas
                if tick % 10 == 0 {
                    if let Some(state) = app.try_state::<crate::settings::SettingsState>() {
                        if let Ok(guard) = state.current.lock() {
                            let settings = guard.clone();
                            drop(guard);
                            if settings.windows_mode == "embedded" {
                                let _ = sync_windows_embedded_if_changed(&app, &settings);
                            }
                        }
                    }
                }
            }
        })
        .ok();
}

/// Detecta la altura actual del Dock en macOS en puntos lógicos (con clamp seguro 44..=86)
#[cfg(target_os = "macos")]
pub fn get_macos_dock_height() -> u32 {
    use std::process::Command;

    // 1. Intentar leer la preferencia oficial `tilesize` de com.apple.dock
    let tile_size: Option<f64> = Command::new("defaults")
        .args(["read", "com.apple.dock", "tilesize"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok());

    // El marco visual del Dock en macOS añade ~14-16 pt de margen superior/inferior sobre tilesize
    if let Some(ts) = tile_size {
        let total = (ts + 14.0).round() as i32;
        return total.clamp(44, 86) as u32;
    }

    // Fallback seguro si no se pudo leer `tilesize`
    58
}

#[cfg(not(target_os = "macos"))]
#[allow(dead_code)]
pub fn get_macos_dock_height() -> u32 {
    58
}

/// Lista los monitores conectados con un identificador estable y nombre legible
#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfoDto>, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "No se encontró la ventana principal".to_string())?;

    let primary = win.primary_monitor().map_err(|e| e.to_string())?;
    let monitors = win.available_monitors().map_err(|e| e.to_string())?;

    let mut result = Vec::with_capacity(monitors.len());
    for (idx, m) in monitors.into_iter().enumerate() {
        let pos = m.position();
        let size = m.size();
        let is_primary = primary
            .as_ref()
            .map(|p| p.position().x == pos.x && p.position().y == pos.y && p.size().width == size.width && p.size().height == size.height)
            .unwrap_or(idx == 0);

        let id = if is_primary {
            "primary".to_string()
        } else {
            format!("monitor-{}", idx)
        };

        let label_suffix = if is_primary { " (Principal)" } else { "" };
        let name = format!(
            "Monitor {}{} — {}×{}",
            idx + 1,
            label_suffix,
            size.width,
            size.height
        );

        result.push(MonitorInfoDto {
            id,
            name,
            is_primary,
            width: size.width,
            height: size.height,
        });
    }

    if result.is_empty() {
        result.push(MonitorInfoDto {
            id: "primary".to_string(),
            name: "Monitor Principal".to_string(),
            is_primary: true,
            width: 1920,
            height: 1080,
        });
    }

    Ok(result)
}

#[cfg(target_os = "windows")]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn get_primary_tray_notify_rect() -> Option<Rect> {
    let tray_class = to_wide_null("Shell_TrayWnd");
    let notify_class = to_wide_null("TrayNotifyWnd");
    unsafe {
        let hwnd_tray = FindWindowW(tray_class.as_ptr(), std::ptr::null());
        if hwnd_tray == 0 {
            return None;
        }
        let hwnd_notify = FindWindowExW(hwnd_tray, 0, notify_class.as_ptr(), std::ptr::null());
        if hwnd_notify == 0 {
            return None;
        }
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd_notify, &mut rect) != 0 {
            Some(rect)
        } else {
            None
        }
    }
}

#[cfg(target_os = "windows")]
fn get_taskbar_hwnd_and_rect_for_monitor(rc_monitor: Rect, is_primary: bool) -> Option<(isize, Rect)> {
    if is_primary {
        let tray_class = to_wide_null("Shell_TrayWnd");
        unsafe {
            let hwnd = FindWindowW(tray_class.as_ptr(), std::ptr::null());
            if hwnd != 0 {
                let mut rect = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetWindowRect(hwnd, &mut rect) != 0 && rect.right > rect.left && rect.bottom > rect.top {
                    return Some((hwnd, rect));
                }
            }
        }
        return None;
    }

    let sec_class = to_wide_null("Shell_SecondaryTrayWnd");
    unsafe {
        let mut child_after: isize = 0;
        loop {
            let hwnd = FindWindowExW(0, child_after, sec_class.as_ptr(), std::ptr::null());
            if hwnd == 0 {
                break;
            }
            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut rect) != 0 && rect.right > rect.left && rect.bottom > rect.top {
                let cx = (rect.left + rect.right) / 2;
                let cy = (rect.top + rect.bottom) / 2;
                if cx >= rc_monitor.left
                    && cx <= rc_monitor.right
                    && cy >= rc_monitor.top
                    && cy <= rc_monitor.bottom
                {
                    return Some((hwnd, rect));
                }
            }
            child_after = hwnd;
        }
    }
    None
}

/// Detecta mediante UI Automation dónde terminan los iconos de Inicio y aplicaciones en la barra
/// de tareas para que, al anclar a la izquierda, el reproductor se coloque después de las apps
/// sin taparlas (y si los iconos están centrados con espacio libre a la izquierda, usa el borde izquierdo).
#[cfg(target_os = "windows")]
fn detect_left_safe_x_after_taskbar_apps(
    taskbar_hwnd: isize,
    rc_monitor: Rect,
    tray_notify_rect: Option<Rect>,
    is_primary: bool,
    scale: f64,
) -> Option<i32> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ButtonControlTypeId,
        UIA_ControlTypePropertyId,
    };

    let width_phys = (WINDOWS_EMBEDDED_WIDTH * scale).round() as i32;
    let margin_phys = (10.0 * scale).round() as i32;
    let right_limit_x = if is_primary {
        tray_notify_rect
            .filter(|t| t.right > t.left && t.left > rc_monitor.left)
            .map(|t| t.left - margin_phys)
            .unwrap_or(rc_monitor.right - (180.0 * scale).round() as i32)
    } else {
        rc_monitor.right - (100.0 * scale).round() as i32
    };

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL).ok()?;
        let root = uia.ElementFromHandle(HWND(taskbar_hwnd as _)).ok()?;
        let cond = uia
            .CreatePropertyCondition(
                UIA_ControlTypePropertyId,
                &VARIANT::from(UIA_ButtonControlTypeId.0 as i32),
            )
            .ok()?;
        let elems = root.FindAll(TreeScope_Descendants, &cond).ok()?;
        let len = elems.Length().ok()?;

        let mut min_left = i32::MAX;
        let mut max_right = i32::MIN;
        let mut found = false;

        for i in 0..len {
            if let Ok(el) = elems.GetElement(i) {
                if let Ok(r) = el.CurrentBoundingRectangle() {
                    let w = r.right - r.left;
                    let h = r.bottom - r.top;
                    if w <= 0 || h <= 0 {
                        continue;
                    }
                    // Ignorar botones que pertenezcan al área de notificaciones/reloj derecho
                    if r.left < rc_monitor.left - 4 || r.right >= right_limit_x {
                        continue;
                    }
                    // Ignorar contenedores excesivamente anchos que abarquen casi toda la barra
                    if w > (rc_monitor.right - rc_monitor.left) / 2 {
                        continue;
                    }
                    found = true;
                    if r.left < min_left {
                        min_left = r.left;
                    }
                    if r.right > max_right {
                        max_right = r.right;
                    }
                }
            }
        }

        if !found {
            return None;
        }

        // Si los iconos están centrados y hay espacio de sobra en el borde izquierdo, usar el extremo izquierdo
        if min_left >= rc_monitor.left + width_phys + margin_phys * 2 {
            return Some(rc_monitor.left + margin_phys);
        }

        // Si los iconos están alineados a la izquierda, colocar el reproductor justo después del último icono
        Some(max_right + margin_phys)
    }
}

#[cfg(target_os = "windows")]
fn resolve_windows_embedded_geometry(
    app: &AppHandle,
    settings: &AppSettings,
) -> Result<EmbeddedGeometry, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "No se encontró la ventana principal".to_string())?;

    let primary = win.primary_monitor().map_err(|e| e.to_string())?;
    let monitors = win.available_monitors().map_err(|e| e.to_string())?;

    // Seleccionar monitor configurado con fallback al primario si fue desconectado
    let selected = if settings.windows_monitor_id == "primary" {
        primary.clone().or_else(|| monitors.first().cloned())
    } else {
        let target_idx = settings
            .windows_monitor_id
            .strip_prefix("monitor-")
            .and_then(|s| s.parse::<usize>().ok());
        target_idx
            .and_then(|idx| monitors.get(idx).cloned())
            .or_else(|| primary.clone())
            .or_else(|| monitors.first().cloned())
    }
    .ok_or_else(|| "No hay monitores disponibles".to_string())?;

    let scale = selected.scale_factor();
    let mon_pos = selected.position();
    let mon_size = selected.size();
    let is_primary = primary
        .as_ref()
        .map(|p| p.position().x == mon_pos.x && p.position().y == mon_pos.y)
        .unwrap_or(true);

    let center_pt = Point {
        x: mon_pos.x + (mon_size.width as i32) / 2,
        y: mon_pos.y + (mon_size.height as i32) / 2,
    };
    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    let mut rc_monitor = Rect {
        left: mon_pos.x,
        top: mon_pos.y,
        right: mon_pos.x + mon_size.width as i32,
        bottom: mon_pos.y + mon_size.height as i32,
    };
    let mut rc_work = rc_monitor;

    unsafe {
        let hmon = MonitorFromPoint(center_pt, MONITOR_DEFAULTTONEAREST);
        if hmon != 0 {
            let mut mi = MonitorInfo {
                cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                rc_monitor,
                rc_work,
                dw_flags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                rc_monitor = mi.rc_monitor;
                rc_work = mi.rc_work;
            }
        }
    }

    let taskbar_info = get_taskbar_hwnd_and_rect_for_monitor(rc_monitor, is_primary);
    let taskbar_rect = taskbar_info.map(|(_, r)| r);
    let tray_notify_rect = if is_primary {
        get_primary_tray_notify_rect()
    } else {
        None
    };

    let left_safe_x = if settings.windows_side == "left" {
        taskbar_info.and_then(|(hwnd, _)| {
            detect_left_safe_x_after_taskbar_apps(
                hwnd,
                rc_monitor,
                tray_notify_rect,
                is_primary,
                scale,
            )
        })
    } else {
        None
    };

    Ok(compute_windows_embedded_geometry(
        rc_monitor,
        rc_work,
        taskbar_rect,
        tray_notify_rect,
        left_safe_x,
        is_primary,
        &settings.windows_side,
        scale,
    ))
}

#[cfg(target_os = "windows")]
fn sync_windows_embedded_if_changed(
    app: &AppHandle,
    settings: &AppSettings,
) -> Result<(), String> {
    let geom = resolve_windows_embedded_geometry(app, settings)?;
    let changed = {
        let guard = LAST_EMBEDDED_GEOMETRY.lock().map_err(|e| e.to_string())?;
        *guard != Some(geom)
    };
    if changed {
        let _ = apply_windows_embedded_layout(app, settings)?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn apply_windows_embedded_layout(
    app: &AppHandle,
    settings: &AppSettings,
) -> Result<u32, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "No se encontró la ventana principal".to_string())?;

    let geom = resolve_windows_embedded_geometry(app, settings)?;

    // 1. Mover primero al monitor destino y dimensionar atómicamente con SetWindowPos.
    // Hacer dos pasadas atómicas evita que WM_DPICHANGED al cruzar monitores con distinto DPI
    // deje temporalmente el tamaño desfasado hasta el siguiente repintado del escritorio.
    let raw_win = win.as_ref().window();
    if let Ok(hwnd) = raw_win.hwnd() {
        let hwnd_val = hwnd.0 as isize;
        unsafe {
            SetWindowPos(
                hwnd_val,
                HWND_TOPMOST,
                geom.x,
                geom.y,
                geom.width as i32,
                geom.height as i32,
                SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            SetWindowPos(
                hwnd_val,
                HWND_TOPMOST,
                geom.x,
                geom.y,
                geom.width as i32,
                geom.height as i32,
                SWP_NOACTIVATE,
            );
        }
    } else {
        win.set_position(tauri::Position::Physical(PhysicalPosition {
            x: geom.x,
            y: geom.y,
        }))
        .map_err(|e| e.to_string())?;
        win.set_size(tauri::Size::Physical(PhysicalSize {
            width: geom.width,
            height: geom.height,
        }))
        .map_err(|e| e.to_string())?;
    }

    apply_toolwindow_style(&raw_win);
    reinforce_topmost_noactivate(&raw_win);
    WINDOWS_EMBEDDED_ACTIVE.store(true, Ordering::Relaxed);

    if let Ok(mut guard) = LAST_EMBEDDED_GEOMETRY.lock() {
        *guard = Some(geom);
    }

    Ok(geom.logical_height)
}

/// Aplica o limpia el efecto nativo Liquid Glass de macOS (NSGlassEffectView con fallback a Vibrancy)
#[cfg(target_os = "macos")]
fn apply_macos_visual_style(win: &tauri::WebviewWindow, is_liquid_glass: bool, corner_radius: f64) {
    use window_vibrancy::{
        apply_liquid_glass, apply_vibrancy, clear_liquid_glass, clear_vibrancy, LiquidGlassOptions,
        NSGlassEffectViewStyle, NSVisualEffectMaterial, NSVisualEffectState,
    };

    let _ = clear_liquid_glass(win);
    let _ = clear_vibrancy(win);

    if is_liquid_glass {
        let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Clear)
            .radius(corner_radius)
            .opaque(false)
            .interactive(false);

        if apply_liquid_glass(win, options).is_err() {
            let _ = apply_vibrancy(
                win,
                NSVisualEffectMaterial::HudWindow,
                Some(NSVisualEffectState::Active),
                Some(corner_radius),
            );
        }
    }
}

/// Aplica el modo de ventana activo según la configuración y devuelve el payload efectivo para el frontend
pub fn apply_window_mode(app: &AppHandle, settings: &AppSettings) -> EffectiveSettingsPayload {
    let platform = current_platform_name();

    #[cfg(target_os = "macos")]
    {
        let is_mini = settings.macos_mode == "mini";
        let is_glass = settings.macos_style == "liquidglass";

        let (win_w, win_h, target_h, corner_radius) = if is_mini {
            (
                MACOS_MINI_WIDTH,
                MACOS_MINI_HEIGHT as f64,
                MACOS_MINI_HEIGHT,
                12.0,
            )
        } else if is_glass {
            (
                NORMAL_CARD_WIDTH,
                NORMAL_CARD_HEIGHT as f64,
                NORMAL_CARD_HEIGHT,
                22.0,
            )
        } else {
            (
                NORMAL_WINDOW_WIDTH,
                NORMAL_WINDOW_HEIGHT,
                NORMAL_CARD_HEIGHT,
                22.0,
            )
        };

        if let Some(win) = app.get_webview_window("main") {
            let _ = win.set_size(tauri::Size::Logical(LogicalSize {
                width: win_w,
                height: win_h,
            }));
            apply_macos_visual_style(&win, is_glass, corner_radius);
        }

        return EffectiveSettingsPayload {
            settings: settings.clone(),
            platform,
            is_compact: is_mini,
            is_embedded: false,
            is_liquid_glass: is_glass,
            is_acrylic: false,
            target_height: target_h,
        };
    }

    #[cfg(target_os = "windows")]
    {
        if settings.windows_mode == "embedded" {
            let h = apply_windows_embedded_layout(app, settings).unwrap_or(48);
            return EffectiveSettingsPayload {
                settings: settings.clone(),
                platform,
                is_compact: true,
                is_embedded: true,
                is_liquid_glass: false,
                is_acrylic: false,
                target_height: h,
            };
        } else {
            let was_embedded = WINDOWS_EMBEDDED_ACTIVE.swap(false, Ordering::Relaxed);
            let is_acrylic = settings.windows_style == "acrylic";
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_size(tauri::Size::Logical(LogicalSize {
                    width: NORMAL_WINDOW_WIDTH,
                    height: NORMAL_WINDOW_HEIGHT,
                }));
                let raw_win = win.as_ref().window();
                apply_toolwindow_style(&raw_win);
                if was_embedded {
                    let _ = snap_to_bottom_right(raw_win);
                }
            }
            return EffectiveSettingsPayload {
                settings: settings.clone(),
                platform,
                is_compact: false,
                is_embedded: false,
                is_liquid_glass: false,
                is_acrylic,
                target_height: NORMAL_CARD_HEIGHT,
            };
        }
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let _ = app;
        EffectiveSettingsPayload {
            settings: settings.clone(),
            platform,
            is_compact: false,
            is_embedded: false,
            is_liquid_glass: false,
            is_acrylic: false,
            target_height: NORMAL_CARD_HEIGHT,
        }
    }
}

/// Abre o enfoca la ventana de configuración (creada bajo demanda)
#[tauri::command]
pub fn open_settings_window(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("settings") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    let builder = WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html?view=settings".into()),
    )
    .title("Banana Music Controller")
    .title_bar_style(tauri::TitleBarStyle::Overlay)
    .hidden_title(true)
    .inner_size(440.0, 420.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .center()
    .always_on_top(true);

    #[cfg(not(target_os = "macos"))]
    let builder = WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html?view=settings".into()),
    )
    .title("Banana Music Controller")
    .decorations(false)
    .inner_size(420.0, 560.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .center()
    .always_on_top(true);

    let win = builder.build().map_err(|e| e.to_string())?;
    let _ = win.set_focus();
    Ok(())
}

/// Menú contextual nativo (Clic derecho sobre el widget)
#[tauri::command]
pub fn show_widget_context_menu(window: Window) -> Result<(), String> {
    let menu = Menu::new(&window).map_err(|e| e.to_string())?;
    let settings_item = MenuItem::with_id(&window, "settings", "Configuración", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let snap_item = MenuItem::with_id(&window, "snap", "Alinear a la esquina", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let close_item = MenuItem::with_id(&window, "close", "Cerrar", true, None::<&str>)
        .map_err(|e| e.to_string())?;

    menu.append(&settings_item).map_err(|e| e.to_string())?;
    menu.append(&snap_item).map_err(|e| e.to_string())?;
    menu.append(&close_item).map_err(|e| e.to_string())?;
    menu.popup(window).map_err(|e| e.to_string())?;
    Ok(())
}

/// Posiciona la ventana en la esquina inferior derecha del monitor actual
/// respetando el área de trabajo (barra de tareas) y un margen de 16px.
#[tauri::command]
pub fn snap_to_bottom_right(window: Window) -> Result<(), String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "No se encontró el monitor activo actual".to_string())?;

    let scale_factor = monitor.scale_factor();
    #[cfg(not(target_os = "macos"))]
    let margin = (16.0 * scale_factor).round() as i32;
    let window_size = window.outer_size().map_err(|e| e.to_string())?;
    let window_w = window_size.width as i32;
    let window_h = window_size.height as i32;

    #[cfg(target_os = "windows")]
    {
        if let Ok(hwnd) = window.hwnd() {
            let hwnd_val = hwnd.0 as isize;
            const MONITOR_DEFAULTTONEAREST: u32 = 2;
            let hmonitor = unsafe { MonitorFromWindow(hwnd_val, MONITOR_DEFAULTTONEAREST) };
            if hmonitor != 0 {
                let mut mi = MonitorInfo {
                    cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                    rc_monitor: Rect { left: 0, top: 0, right: 0, bottom: 0 },
                    rc_work: Rect { left: 0, top: 0, right: 0, bottom: 0 },
                    dw_flags: 0,
                };
                let success = unsafe { GetMonitorInfoW(hmonitor, &mut mi) };
                if success != 0 {
                    let x = mi.rc_work.right - window_w - margin;
                    let y = mi.rc_work.bottom - window_h - margin;

                    return window
                        .set_position(tauri::Position::Physical(PhysicalPosition { x, y }))
                        .map_err(|e| e.to_string());
                }
            }
        }

        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let x = monitor_pos.x + monitor_size.width as i32 - window_w - margin;
        let y = monitor_pos.y + monitor_size.height as i32 - window_h - margin;

        window
            .set_position(tauri::Position::Physical(PhysicalPosition { x, y }))
            .map_err(|e| e.to_string())
    }

    #[cfg(target_os = "macos")]
    {
        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let margin_right = (20.0 * scale_factor).round() as i32;
        let margin_bottom = (40.0 * scale_factor).round() as i32;
        let x = monitor_pos.x + monitor_size.width as i32 - window_w - margin_right;
        let y = monitor_pos.y + monitor_size.height as i32 - window_h - margin_bottom;

        window
            .set_position(tauri::Position::Physical(PhysicalPosition { x, y }))
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let x = monitor_pos.x + monitor_size.width as i32 - window_w - margin;
        let y = monitor_pos.y + monitor_size.height as i32 - window_h - margin;

        window
            .set_position(tauri::Position::Physical(PhysicalPosition { x, y }))
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Cierre limpio y ordenado de la aplicación
#[tauri::command]
pub fn close_app(app_handle: AppHandle) {
    app_handle.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_geometry_detects_top_small_taskbar_and_aligns_beside_tray() {
        // Monitor 1920x1080 con barra de tareas superior pequeña de 36px y TrayNotifyWnd en [1680..1920]
        let rc_monitor = WinRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let rc_work = WinRect {
            left: 0,
            top: 36,
            right: 1920,
            bottom: 1080,
        };
        let tray = WinRect {
            left: 1680,
            top: 0,
            right: 1920,
            bottom: 36,
        };

        let g = compute_windows_embedded_geometry(
            rc_monitor,
            rc_work,
            None,
            Some(tray),
            None,
            true,
            "right",
            1.0,
        );

        assert_eq!(g.y, 2, "Debe quedar dentro de la barra superior con inset de 2px");
        assert_eq!(g.height, 32, "Altura física debe ser 36 - 4 = 32px");
        assert_eq!(g.logical_height, 32);
        assert_eq!(g.x, 1680 - 196 - 10, "Debe quedar justo a la izquierda del System Tray");
    }

    #[test]
    fn embedded_geometry_detects_bottom_standard_taskbar() {
        let rc_monitor = WinRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let rc_work = WinRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };

        let g = compute_windows_embedded_geometry(
            rc_monitor,
            rc_work,
            None,
            None,
            None,
            true,
            "right",
            1.0,
        );

        assert_eq!(g.y, 1034);
        assert_eq!(g.height, 44);
        assert_eq!(g.logical_height, 44);
        assert!(g.x < 1920 - 196);
    }

    #[test]
    fn embedded_geometry_ignores_degenerate_tray_rect() {
        let rc_monitor = WinRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let rc_work = WinRect {
            left: 0,
            top: 40,
            right: 1920,
            bottom: 1080,
        };
        let bad_tray = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };

        let g = compute_windows_embedded_geometry(
            rc_monitor,
            rc_work,
            None,
            Some(bad_tray),
            None,
            true,
            "right",
            1.0,
        );

        assert_eq!(g.x, 1920 - 196 - 170);
    }

    #[test]
    fn embedded_geometry_left_side_respects_apps_end_x() {
        let rc_monitor = WinRect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let rc_work = WinRect {
            left: 0,
            top: 36,
            right: 1920,
            bottom: 1080,
        };
        let tray = WinRect {
            left: 1680,
            top: 0,
            right: 1920,
            bottom: 36,
        };

        let g = compute_windows_embedded_geometry(
            rc_monitor,
            rc_work,
            None,
            Some(tray),
            Some(460),
            true,
            "left",
            1.0,
        );

        assert_eq!(g.x, 460, "Debe colocarse después de los iconos de apps de la izquierda");
        assert_eq!(g.y, 2);
    }
}
