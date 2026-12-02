use crate::settings::{current_platform_name, AppSettings, EffectiveSettingsPayload};
use serde::{Deserialize, Serialize};
use tauri::menu::{ContextMenu, Menu, MenuItem};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, Window};

#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "windows")]
use tauri::PhysicalSize;

pub const NORMAL_WINDOW_WIDTH: f64 = 330.0;
pub const NORMAL_WINDOW_HEIGHT: f64 = 86.0;
pub const NORMAL_CARD_HEIGHT: u32 = 70;
pub const COMPACT_WINDOW_WIDTH: f64 = 276.0;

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
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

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
}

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

/// Inicia un mantenedor liviano de z-order para Windows cuando el modo embebido está activo
#[cfg(target_os = "windows")]
pub fn start_windows_embedded_zorder_keeper(app: AppHandle) {
    std::thread::Builder::new()
        .name("win-taskbar-zorder-keeper".to_string())
        .spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            if WINDOWS_EMBEDDED_ACTIVE.load(Ordering::Relaxed) {
                if let Some(win) = app.get_webview_window("main") {
                    if win.is_visible().unwrap_or(false) {
                        reinforce_topmost_noactivate(&win.as_ref().window());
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
fn apply_windows_embedded_layout(
    app: &AppHandle,
    settings: &AppSettings,
) -> Result<u32, String> {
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

    // Consultar rc_monitor y rc_work exactos con GetMonitorInfoW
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

    // Calcular altura real de la barra de tareas en píxeles físicos
    let raw_taskbar_h = rc_monitor.bottom - rc_work.bottom;
    let taskbar_h_phys = if raw_taskbar_h >= (32.0 * scale) as i32 && raw_taskbar_h <= (96.0 * scale) as i32 {
        raw_taskbar_h
    } else {
        (48.0 * scale).round() as i32
    };

    let width_phys = (COMPACT_WINDOW_WIDTH * scale).round() as i32;
    let margin_phys = (12.0 * scale).round() as i32;
    let y_phys = rc_monitor.bottom - taskbar_h_phys;

    let x_phys = if settings.windows_side == "left" {
        rc_monitor.left + margin_phys
    } else {
        // Lado derecho: respetar el área del reloj/System Tray en el monitor principal
        if is_primary {
            if let Some(tray_rect) = get_primary_tray_notify_rect() {
                (tray_rect.left - width_phys - margin_phys).max(rc_monitor.left + margin_phys)
            } else {
                rc_monitor.right - width_phys - (170.0 * scale).round() as i32
            }
        } else {
            rc_monitor.right - width_phys - (120.0 * scale).round() as i32
        }
    };

    win.set_size(tauri::Size::Physical(PhysicalSize {
        width: width_phys as u32,
        height: taskbar_h_phys as u32,
    }))
    .map_err(|e| e.to_string())?;

    win.set_position(tauri::Position::Physical(PhysicalPosition {
        x: x_phys,
        y: y_phys,
    }))
    .map_err(|e| e.to_string())?;

    let raw_win = win.as_ref().window();
    apply_toolwindow_style(&raw_win);
    reinforce_topmost_noactivate(&raw_win);
    WINDOWS_EMBEDDED_ACTIVE.store(true, Ordering::Relaxed);

    let taskbar_h_logical = ((taskbar_h_phys as f64) / scale).round().clamp(36.0, 80.0) as u32;
    Ok(taskbar_h_logical)
}

/// Aplica el modo de ventana activo según la configuración y devuelve el payload efectivo para el frontend
pub fn apply_window_mode(app: &AppHandle, settings: &AppSettings) -> EffectiveSettingsPayload {
    let platform = current_platform_name();

    #[cfg(target_os = "macos")]
    {
        if settings.macos_mode == "mini" {
            let dock_h = get_macos_dock_height();
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_size(tauri::Size::Logical(LogicalSize {
                    width: COMPACT_WINDOW_WIDTH,
                    height: dock_h as f64,
                }));
            }
            return EffectiveSettingsPayload {
                settings: settings.clone(),
                platform,
                is_compact: true,
                is_embedded: false,
                target_height: dock_h,
            };
        } else {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_size(tauri::Size::Logical(LogicalSize {
                    width: NORMAL_WINDOW_WIDTH,
                    height: NORMAL_WINDOW_HEIGHT,
                }));
            }
            return EffectiveSettingsPayload {
                settings: settings.clone(),
                platform,
                is_compact: false,
                is_embedded: false,
                target_height: NORMAL_CARD_HEIGHT,
            };
        }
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
                target_height: h,
            };
        } else {
            let was_embedded = WINDOWS_EMBEDDED_ACTIVE.swap(false, Ordering::Relaxed);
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
    let (width, height) = (380.0, 250.0);
    #[cfg(not(target_os = "macos"))]
    let (width, height) = (420.0, 380.0);

    let builder = WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html?view=settings".into()),
    )
    .title("Configuración — Banana Music Controller")
    .inner_size(width, height)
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
