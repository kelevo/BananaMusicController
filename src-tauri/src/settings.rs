use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Modo de reproductor en macOS: "normal" | "mini"
    #[serde(default = "default_macos_mode")]
    pub macos_mode: String,
    /// Estilo visual en macOS: "dark" | "liquidglass"
    #[serde(default = "default_macos_style")]
    pub macos_style: String,
    /// Modo de reproductor en Windows: "floating" | "embedded"
    #[serde(default = "default_windows_mode")]
    pub windows_mode: String,
    /// Estilo visual en Windows (solo modo flotante): "normal" | "acrylic"
    #[serde(default = "default_windows_style")]
    pub windows_style: String,
    /// Lado de anclaje en la barra de tareas de Windows: "left" | "right"
    #[serde(default = "default_windows_side")]
    pub windows_side: String,
    /// Identificador del monitor destino en Windows: "primary" o índice/nombre estable
    #[serde(default = "default_windows_monitor_id")]
    pub windows_monitor_id: String,
}

fn default_macos_mode() -> String {
    "normal".to_string()
}

fn default_macos_style() -> String {
    "dark".to_string()
}

fn default_windows_mode() -> String {
    "floating".to_string()
}

fn default_windows_style() -> String {
    "normal".to_string()
}

fn default_windows_side() -> String {
    "right".to_string()
}

fn default_windows_monitor_id() -> String {
    "primary".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            macos_mode: default_macos_mode(),
            macos_style: default_macos_style(),
            windows_mode: default_windows_mode(),
            windows_style: default_windows_style(),
            windows_side: default_windows_side(),
            windows_monitor_id: default_windows_monitor_id(),
        }
    }
}

impl AppSettings {
    /// Normaliza valores desconocidos a valores válidos por defecto
    pub fn sanitized(mut self) -> Self {
        if self.macos_mode != "normal" && self.macos_mode != "mini" {
            self.macos_mode = default_macos_mode();
        }
        if self.macos_style != "dark" && self.macos_style != "liquidglass" {
            self.macos_style = default_macos_style();
        }
        if self.windows_mode != "floating" && self.windows_mode != "embedded" {
            self.windows_mode = default_windows_mode();
        }
        if self.windows_style != "normal" && self.windows_style != "acrylic" {
            self.windows_style = default_windows_style();
        }
        if self.windows_side != "left" && self.windows_side != "right" {
            self.windows_side = default_windows_side();
        }
        if self.windows_monitor_id.trim().is_empty() {
            self.windows_monitor_id = default_windows_monitor_id();
        }
        self
    }
}

/// Payload enriquecido enviado al frontend con la configuración + geometría activa
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveSettingsPayload {
    pub settings: AppSettings,
    pub platform: String,
    pub is_compact: bool,
    pub is_embedded: bool,
    pub is_liquid_glass: bool,
    pub is_acrylic: bool,
    pub target_height: u32,
}

pub struct SettingsState {
    pub current: Mutex<AppSettings>,
}

impl SettingsState {
    pub fn new(initial: AppSettings) -> Self {
        Self {
            current: Mutex::new(initial),
        }
    }
}

fn settings_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("settings.json"))
}

/// Carga la configuración desde disco o devuelve valores por defecto si no existe
pub fn load_settings(app: &AppHandle) -> AppSettings {
    let Some(path) = settings_file_path(app) else {
        return AppSettings::default();
    };

    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str::<AppSettings>(&content)
            .map(AppSettings::sanitized)
            .unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

/// Guarda la configuración en disco creando el directorio padre si es necesario
pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path(app)
        .ok_or_else(|| "No se pudo resolver el directorio de configuración".to_string())?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn current_platform_name() -> String {
    #[cfg(target_os = "macos")]
    {
        "macos".to_string()
    }
    #[cfg(target_os = "windows")]
    {
        "windows".to_string()
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        "other".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_values() {
        let s = AppSettings::default();
        assert_eq!(s.macos_mode, "normal");
        assert_eq!(s.macos_style, "dark");
        assert_eq!(s.windows_mode, "floating");
        assert_eq!(s.windows_style, "normal");
        assert_eq!(s.windows_side, "right");
        assert_eq!(s.windows_monitor_id, "primary");
    }

    #[test]
    fn serialize_and_deserialize_camel_case() {
        let original = AppSettings {
            macos_mode: "mini".to_string(),
            macos_style: "liquidglass".to_string(),
            windows_mode: "embedded".to_string(),
            windows_style: "acrylic".to_string(),
            windows_side: "left".to_string(),
            windows_monitor_id: "monitor-1".to_string(),
        };
        let json = serde_json::to_string(&original).expect("serialize");
        assert!(json.contains("macosMode"));
        assert!(json.contains("macosStyle"));
        assert!(json.contains("windowsMode"));
        assert!(json.contains("windowsStyle"));
        assert!(json.contains("windowsSide"));
        assert!(json.contains("windowsMonitorId"));

        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, original);
    }

    #[test]
    fn sanitize_invalid_values_falls_back_to_defaults() {
        let invalid = AppSettings {
            macos_mode: "invalid".to_string(),
            macos_style: "glassy".to_string(),
            windows_mode: "unknown".to_string(),
            windows_style: "mica-invalid".to_string(),
            windows_side: "center".to_string(),
            windows_monitor_id: "   ".to_string(),
        };
        let clean = invalid.sanitized();
        assert_eq!(clean, AppSettings::default());
    }

    #[test]
    fn partial_json_deserializes_with_defaults() {
        let json = r#"{"macosMode": "mini"}"#;
        let parsed: AppSettings = serde_json::from_str(json).expect("partial deserialize");
        assert_eq!(parsed.macos_mode, "mini");
        assert_eq!(parsed.macos_style, "dark");
        assert_eq!(parsed.windows_mode, "floating");
        assert_eq!(parsed.windows_style, "normal");
        assert_eq!(parsed.windows_side, "right");
        assert_eq!(parsed.windows_monitor_id, "primary");
    }
}
