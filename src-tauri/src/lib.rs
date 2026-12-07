pub mod media_controller;
#[cfg(target_os = "macos")]
pub mod media_controller_macos;
pub mod window_manager;
pub mod audio_visualizer;
pub mod settings;

use settings::{AppSettings, EffectiveSettingsPayload, SettingsState};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};

pub fn run_gsmtc_query_cli() {
    media_controller::run_gsmtc_query_cli();
}

pub fn run_gsmtc_seek_cli(seconds: f64) {
    media_controller::run_gsmtc_seek_cli(seconds);
}

#[tauri::command]
fn get_app_settings(
    app: AppHandle,
    state: State<SettingsState>,
) -> Result<EffectiveSettingsPayload, String> {
    let current = state
        .current
        .lock()
        .map_err(|e| e.to_string())?
        .clone();
    Ok(window_manager::apply_window_mode(&app, &current))
}

#[tauri::command]
fn update_app_settings(
    app: AppHandle,
    state: State<SettingsState>,
    new_settings: AppSettings,
) -> Result<EffectiveSettingsPayload, String> {
    let clean = new_settings.sanitized();
    {
        let mut guard = state.current.lock().map_err(|e| e.to_string())?;
        *guard = clean.clone();
    }
    let _ = settings::save_settings(&app, &clean);
    let effective = window_manager::apply_window_mode(&app, &clean);
    let _ = app.emit("settings-changed", &effective);
    Ok(effective)
}

#[tauri::command]
fn get_platform_info() -> String {
    settings::current_platform_name()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Desactivar el subsistema de audio de Chromium en WebView2 para aislar completamente audiodg.exe
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--mute-audio --disable-audio-output --disable-features=AudioServiceOutOfProcess",
        );
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Ocultar del Dock en macOS (política accesoria de barra de menú / widget)
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Cargar configuración persistida y aplicarla a la ventana principal
            let initial_settings = settings::load_settings(app.handle());
            app.manage(SettingsState::new(initial_settings.clone()));

            // Reforzar que en Windows no aparezca en la barra de tareas
            if let Some(win) = app.get_webview_window("main") {
                window_manager::apply_toolwindow_style(&win.as_ref().window());
            }

            let effective = window_manager::apply_window_mode(app.handle(), &initial_settings);
            let _ = app.emit("settings-changed", &effective);

            #[cfg(target_os = "windows")]
            window_manager::start_windows_embedded_zorder_keeper(app.handle().clone());

            // 1. Configurar menú del System Tray / Barra de Menús
            let toggle_item =
                MenuItem::with_id(app, "toggle", "Mostrar / Ocultar", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(app, "settings", "Configuración", true, None::<&str>)?;
            let snap_item =
                MenuItem::with_id(app, "snap", "Alinear a la esquina", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Cerrar", true, None::<&str>)?;
            let tray_menu = Menu::with_items(
                app,
                &[&toggle_item, &settings_item, &snap_item, &quit_item],
            )?;
            #[cfg(target_os = "macos")]
            let tray_icon = Image::from_bytes(include_bytes!("../icons/tray@2x.png"))?;
            #[cfg(not(target_os = "macos"))]
            let tray_icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;

            let tray_builder = TrayIconBuilder::new()
                .icon(tray_icon)
                .menu(&tray_menu)
                .tooltip("Banana Music Controller")
                .show_menu_on_left_click(false);
            #[cfg(target_os = "macos")]
            let tray_builder = tray_builder.icon_as_template(true);

            let _tray = tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "settings" => {
                        let _ = window_manager::open_settings_window(app.clone());
                    }
                    "toggle" => {
                        if let Some(win) = app.get_webview_window("main") {
                            if let Ok(is_visible) = win.is_visible() {
                                if is_visible {
                                    let _ = win.hide();
                                } else {
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                    window_manager::apply_toolwindow_style(&win.as_ref().window());
                                }
                            }
                        }
                    }
                    "snap" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = window_manager::snap_to_bottom_right(win.as_ref().window());
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("main") {
                            if let Ok(is_visible) = win.is_visible() {
                                if is_visible {
                                    let _ = win.hide();
                                } else {
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                    window_manager::apply_toolwindow_style(&win.as_ref().window());
                                }
                            }
                        }
                    }
                })
                .build(app)?;

            media_controller::start_media_sync_loop(app.handle().clone());
            audio_visualizer::start_audio_visualizer(app.handle().clone());
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "close" | "quit" => {
                app.exit(0);
            }
            "settings" => {
                let _ = window_manager::open_settings_window(app.clone());
            }
            "snap" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = window_manager::snap_to_bottom_right(win.as_ref().window());
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            window_manager::snap_to_bottom_right,
            window_manager::close_app,
            window_manager::show_widget_context_menu,
            window_manager::list_monitors,
            window_manager::open_settings_window,
            get_app_settings,
            update_app_settings,
            get_platform_info,
            media_controller::get_media_state,
            media_controller::media_play_pause,
            media_controller::media_next,
            media_controller::media_previous,
            media_controller::media_seek,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
