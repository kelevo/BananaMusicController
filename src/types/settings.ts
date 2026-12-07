export type MacOSPlayerMode = "normal" | "mini";
export type MacOSVisualStyle = "dark" | "liquidglass";
export type WindowsPlayerMode = "floating" | "embedded";
export type WindowsTaskbarSide = "left" | "right";
export type PlatformKind = "macos" | "windows" | "other";

export interface AppSettings {
  macosMode: MacOSPlayerMode;
  macosStyle: MacOSVisualStyle;
  windowsMode: WindowsPlayerMode;
  windowsSide: WindowsTaskbarSide;
  windowsMonitorId: string;
}

export interface EffectiveSettingsPayload {
  settings: AppSettings;
  platform: PlatformKind;
  isCompact: boolean;
  isEmbedded: boolean;
  isLiquidGlass: boolean;
  targetHeight: number;
}

export interface MonitorInfo {
  id: string;
  name: string;
  isPrimary: boolean;
  width: number;
  height: number;
}
