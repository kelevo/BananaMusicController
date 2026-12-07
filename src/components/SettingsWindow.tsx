import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AppSettings,
  EffectiveSettingsPayload,
  MonitorInfo,
  PlatformKind,
} from "../types/settings";
import logoCompletoBlanco from "../assets/branding/LogoCompletoBlanco.svg";
import logoKelevo from "../assets/branding/LogoMinusOneKelevo.svg";
import "../styles/settings.css";

const defaultSettings: AppSettings = {
  macosMode: "normal",
  macosStyle: "dark",
  windowsMode: "floating",
  windowsSide: "right",
  windowsMonitorId: "primary",
};

export const SettingsWindow: React.FC = () => {
  const [settings, setSettings] = useState<AppSettings>(defaultSettings);
  const [platform, setPlatform] = useState<PlatformKind>("macos");
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [saving, setSaving] = useState<boolean>(false);

  const loadMonitors = async () => {
    try {
      const list = await invoke<MonitorInfo[]>("list_monitors");
      setMonitors(list);
    } catch (err) {
      console.warn("No se pudieron listar los monitores:", err);
    }
  };

  useEffect(() => {
    document.body.classList.add("settings-window-body");

    invoke<EffectiveSettingsPayload>("get_app_settings")
      .then((payload) => {
        if (payload) {
          setSettings(payload.settings);
          setPlatform(payload.platform);
          if (payload.platform === "windows") {
            loadMonitors();
          }
        }
      })
      .catch((err) => console.warn("Error cargando configuración:", err));

    const unlistenPromise = listen<EffectiveSettingsPayload>(
      "settings-changed",
      (event) => {
        if (event.payload) {
          setSettings(event.payload.settings);
          setPlatform(event.payload.platform);
        }
      }
    );

    return () => {
      document.body.classList.remove("settings-window-body");
      unlistenPromise.then((u) => u());
    };
  }, []);

  const persistUpdate = async (next: AppSettings) => {
    setSettings(next);
    setSaving(true);
    try {
      const effective = await invoke<EffectiveSettingsPayload>(
        "update_app_settings",
        { newSettings: next }
      );
      if (effective) {
        setSettings(effective.settings);
      }
    } catch (err) {
      console.error("Error guardando configuración:", err);
    } finally {
      setSaving(false);
    }
  };

  if (platform === "macos") {
    return (
      <div className="settings-macos-container">
        <div className="settings-macos-titlebar" data-tauri-drag-region>
          <span className="settings-macos-titlebar-text" data-tauri-drag-region>
            Banana Music Controller
          </span>
        </div>

        <header className="settings-macos-brand">
          <img
            src={logoCompletoBlanco}
            alt="Banana Music Controller"
            className="settings-macos-logo"
            draggable={false}
          />
        </header>

        <main className="settings-macos-content">
          <section className="settings-macos-section">
            <label className="settings-macos-label">Modo del reproductor</label>
            <div className="settings-macos-pill">
              <button
                type="button"
                className={`settings-macos-pill-btn ${
                  settings.macosMode === "normal" ? "active" : ""
                }`}
                disabled={saving}
                onClick={() =>
                  persistUpdate({ ...settings, macosMode: "normal" })
                }
              >
                Reproductor normal
              </button>
              <button
                type="button"
                className={`settings-macos-pill-btn ${
                  settings.macosMode === "mini" ? "active" : ""
                }`}
                disabled={saving}
                onClick={() =>
                  persistUpdate({ ...settings, macosMode: "mini" })
                }
              >
                Reproductor mini
              </button>
            </div>
          </section>

          <section className="settings-macos-section">
            <label className="settings-macos-label">Estilo</label>
            <div className="settings-macos-pill">
              <button
                type="button"
                className={`settings-macos-pill-btn ${
                  settings.macosStyle === "dark" ? "active" : ""
                }`}
                disabled={saving}
                onClick={() =>
                  persistUpdate({ ...settings, macosStyle: "dark" })
                }
              >
                Dark
              </button>
              <button
                type="button"
                className={`settings-macos-pill-btn ${
                  settings.macosStyle === "liquidglass" ? "active" : ""
                }`}
                disabled={saving}
                onClick={() =>
                  persistUpdate({ ...settings, macosStyle: "liquidglass" })
                }
              >
                Liquidglass
              </button>
            </div>
          </section>
        </main>

        <footer className="settings-macos-footer">
          <img
            src={logoKelevo}
            alt="Kelevo Estudio"
            className="settings-kelevo-logo"
            draggable={false}
          />
        </footer>
      </div>
    );
  }

  return (
    <div className="settings-container">
      <header className="settings-header">
        <h1 className="settings-title">Configuración</h1>
        <p className="settings-subtitle">Banana Music Controller</p>
      </header>

      <main className="settings-content">
        <section className="settings-section">
          <label className="settings-label">Modo de reproductor</label>
          <div className="settings-segmented">
            <button
              type="button"
              className={`settings-seg-btn ${
                settings.windowsMode === "floating" ? "active" : ""
              }`}
              disabled={saving}
              onClick={() =>
                persistUpdate({ ...settings, windowsMode: "floating" })
              }
            >
              Flotante
            </button>
            <button
              type="button"
              className={`settings-seg-btn ${
                settings.windowsMode === "embedded" ? "active" : ""
              }`}
              disabled={saving}
              onClick={() =>
                persistUpdate({ ...settings, windowsMode: "embedded" })
              }
            >
              Embebido en Barra de Tareas
            </button>
          </div>
          <p className="settings-hint">
            {settings.windowsMode === "embedded"
              ? "Integrado directamente en la barra de tareas sin barra de progreso."
              : "Se puede mover libremente a cualquier parte de la pantalla."}
          </p>
        </section>

        {settings.windowsMode === "embedded" && (
          <>
            <section className="settings-section">
              <label className="settings-label">
                Posición en la barra de tareas
              </label>
              <div className="settings-segmented">
                <button
                  type="button"
                  className={`settings-seg-btn ${
                    settings.windowsSide === "left" ? "active" : ""
                  }`}
                  disabled={saving}
                  onClick={() =>
                    persistUpdate({ ...settings, windowsSide: "left" })
                  }
                >
                  Izquierda
                </button>
                <button
                  type="button"
                  className={`settings-seg-btn ${
                    settings.windowsSide === "right" ? "active" : ""
                  }`}
                  disabled={saving}
                  onClick={() =>
                    persistUpdate({ ...settings, windowsSide: "right" })
                  }
                >
                  Derecha
                </button>
              </div>
            </section>

            <section className="settings-section">
              <div className="settings-label-row">
                <label htmlFor="monitor-select" className="settings-label">
                  Monitor
                </label>
                <button
                  type="button"
                  className="settings-refresh-btn"
                  onClick={loadMonitors}
                  title="Actualizar monitores"
                >
                  Actualizar
                </button>
              </div>
              <select
                id="monitor-select"
                className="settings-select"
                value={settings.windowsMonitorId}
                disabled={saving}
                onChange={(e) =>
                  persistUpdate({
                    ...settings,
                    windowsMonitorId: e.target.value,
                  })
                }
              >
                {monitors.length === 0 ? (
                  <option value="primary">Monitor Principal</option>
                ) : (
                  monitors.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name}
                    </option>
                  ))
                )}
              </select>
            </section>
          </>
        )}
      </main>

      <footer className="settings-footer">
        <span className="settings-credits">
          Creado con amor por Patrick J. Hernandez
        </span>
      </footer>
    </div>
  );
};
