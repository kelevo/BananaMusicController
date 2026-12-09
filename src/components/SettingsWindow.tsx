import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  AppSettings,
  EffectiveSettingsPayload,
  MonitorInfo,
  PlatformKind,
} from "../types/settings";
import logoCompletoBlanco from "../assets/branding/LogoCompletoBlanco.svg";
import logoKelevo from "../assets/branding/LogoMinusOneKelevo.svg";
import iconoBarraBlanco from "../assets/branding/IconoBarraMenusTareasBlanco.svg";
import "../styles/settings.css";

const defaultSettings: AppSettings = {
  macosMode: "normal",
  macosStyle: "dark",
  windowsMode: "floating",
  windowsStyle: "normal",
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

  const isWindowsEmbedded = settings.windowsMode === "embedded";

  return (
    <div className="settings-win-container">
      <div className="settings-win-titlebar" data-tauri-drag-region>
        <div className="settings-win-titlebar-left" data-tauri-drag-region>
          <img
            src={iconoBarraBlanco}
            alt=""
            className="settings-win-titlebar-icon"
            draggable={false}
          />
          <span className="settings-win-titlebar-text" data-tauri-drag-region>
            Banana Music Controller
          </span>
        </div>
        <button
          type="button"
          className="settings-win-close-btn"
          aria-label="Cerrar"
          title="Cerrar"
          onClick={() => {
            getCurrentWindow().close().catch(() => {});
          }}
        >
          <svg width="11" height="11" viewBox="0 0 12 12" fill="none">
            <path
              d="M1 1L11 11M11 1L1 11"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
            />
          </svg>
        </button>
      </div>

      <header className="settings-win-brand">
        <img
          src={logoCompletoBlanco}
          alt="Banana Music Controller"
          className="settings-win-logo"
          draggable={false}
        />
      </header>

      <main className="settings-win-content">
        <section className="settings-win-section">
          <label className="settings-win-label">Modo del reproductor</label>
          <div className="settings-macos-pill">
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsMode === "floating" ? "active" : ""
              }`}
              disabled={saving}
              onClick={() =>
                persistUpdate({ ...settings, windowsMode: "floating" })
              }
            >
              Reproductor normal
            </button>
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsMode === "embedded" ? "active" : ""
              }`}
              disabled={saving}
              onClick={() =>
                persistUpdate({ ...settings, windowsMode: "embedded" })
              }
            >
              En barra de tareas
            </button>
          </div>
        </section>

        <section
          className={`settings-win-section ${
            isWindowsEmbedded ? "is-disabled" : ""
          }`}
        >
          <label className="settings-win-label">Estilo</label>
          <div className="settings-macos-pill">
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsStyle === "normal" ? "active" : ""
              }`}
              disabled={saving || isWindowsEmbedded}
              onClick={() =>
                persistUpdate({ ...settings, windowsStyle: "normal" })
              }
            >
              Normal
            </button>
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsStyle === "acrylic" ? "active" : ""
              }`}
              disabled={saving || isWindowsEmbedded}
              onClick={() =>
                persistUpdate({ ...settings, windowsStyle: "acrylic" })
              }
            >
              Acrilica
            </button>
          </div>
          <p className="settings-win-hint">
            El estilo acrílico solo esta disponible cuando el reproductor esta
            en modo normal
          </p>
        </section>

        <section
          className={`settings-win-section ${
            !isWindowsEmbedded ? "is-disabled" : ""
          }`}
        >
          <label className="settings-win-label">
            Posición en la barra de tareas
          </label>
          <div className="settings-macos-pill">
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsSide === "left" ? "active" : ""
              }`}
              disabled={saving || !isWindowsEmbedded}
              onClick={() =>
                persistUpdate({ ...settings, windowsSide: "left" })
              }
            >
              Izquierda
            </button>
            <button
              type="button"
              className={`settings-macos-pill-btn ${
                settings.windowsSide === "right" ? "active" : ""
              }`}
              disabled={saving || !isWindowsEmbedded}
              onClick={() =>
                persistUpdate({ ...settings, windowsSide: "right" })
              }
            >
              Derecha
            </button>
          </div>
        </section>

        <section
          className={`settings-win-section ${
            !isWindowsEmbedded ? "is-disabled" : ""
          }`}
        >
          <label htmlFor="monitor-select" className="settings-win-label">
            Monitor
          </label>
          <div className="settings-win-select-wrap">
            <select
              id="monitor-select"
              className="settings-win-select"
              value={settings.windowsMonitorId}
              disabled={saving || !isWindowsEmbedded}
              onFocus={() => {
                if (monitors.length === 0) loadMonitors();
              }}
              onChange={(e) =>
                persistUpdate({
                  ...settings,
                  windowsMonitorId: e.target.value,
                })
              }
            >
              {monitors.length === 0 ? (
                <option value="primary">Monitor 1 (Principal)</option>
              ) : (
                monitors.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name}
                  </option>
                ))
              )}
            </select>
            <svg
              className="settings-win-select-chevron"
              width="12"
              height="12"
              viewBox="0 0 12 12"
              fill="none"
            >
              <path
                d="M2.5 4.25L6 7.75L9.5 4.25"
                stroke="currentColor"
                strokeWidth="1.6"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
          </div>
        </section>
      </main>

      <footer className="settings-win-footer">
        <img
          src={logoKelevo}
          alt="Kelevo Estudio"
          className="settings-kelevo-logo"
          draggable={false}
        />
      </footer>
    </div>
  );
};
