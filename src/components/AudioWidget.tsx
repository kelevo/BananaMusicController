import React, { useState, useEffect, MouseEvent as ReactMouseEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";

import { MediaState } from "../types/media";
import { ArtworkSection } from "./ArtworkSection";
import { TrackInfoMarquee } from "./TrackInfoMarquee";
import { PlaybackControls } from "./PlaybackControls";
import { ProgressBar } from "./ProgressBar";
import { useAudioProgress } from "../hooks/useAudioProgress";

interface AudioWidgetProps {
  media: MediaState;
  isCompact?: boolean;
  isEmbedded?: boolean;
  isLiquidGlass?: boolean;
  isAcrylic?: boolean;
  targetHeight?: number;
  onLocalProgressTick: (newPos: number) => void;
  onSeek: (newPos: number) => void;
  onTogglePlayPause: () => void;
  onPrevious: () => void;
  onNext: () => void;
  onContextMenu: (e: ReactMouseEvent<HTMLDivElement>) => void;
  onColorExtracted?: (color: string) => void;
}

function hexToRgb(hex: string): [number, number, number] {
  let clean = hex.replace("#", "");
  if (clean.length === 3) {
    clean = clean
      .split("")
      .map((c) => c + c)
      .join("");
  }
  const num = parseInt(clean, 16);
  if (isNaN(num)) return [33, 117, 59];
  return [(num >> 16) & 255, (num >> 8) & 255, num & 255];
}

function hexToRgba(hex: string, alpha: number): string {
  const [r, g, b] = hexToRgb(hex);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

/**
 * Deriva un tono luminoso y contrastante a partir del color de la carátula
 * para el resplandor ambiental en la barra de tareas de Windows.
 */
function hexToContrastingGlowRgba(hex: string, alpha: number): string {
  const [r, g, b] = hexToRgb(hex);
  const lift = (v: number) => Math.min(255, Math.round(v + (255 - v) * 0.28));
  return `rgba(${lift(r)}, ${lift(g)}, ${lift(b)}, ${alpha})`;
}

export const AudioWidget: React.FC<AudioWidgetProps> = ({
  media,
  isCompact = false,
  isEmbedded = false,
  isLiquidGlass = false,
  isAcrylic = false,
  targetHeight = 70,
  onLocalProgressTick,
  onSeek,
  onTogglePlayPause,
  onPrevious,
  onNext,
  onContextMenu,
  onColorExtracted,
}) => {
  const [extractedColor, setExtractedColor] = useState<string | null>(null);

  // Resetear el color extraído si cambia el título o artista
  useEffect(() => {
    setExtractedColor(null);
  }, [media.title, media.artist]);

  // Avance suave de tiempo en el frontend sin sobrecargar el puente IPC ni enviar Seek a Windows
  useAudioProgress({
    status: media.status,
    positionSeconds: media.positionSeconds,
    durationSeconds: media.durationSeconds,
    onUpdatePosition: onLocalProgressTick,
  });

  // Arrastre de Ventana (Solo botón izquierdo, fuera de elementos interactivos y deshabilitado en modo embebido)
  const handleMouseDown = async (e: ReactMouseEvent<HTMLDivElement>) => {
    if (isEmbedded) return;
    if (e.button === 0) {
      const target = e.target as HTMLElement;
      if (!target.closest(".interactive")) {
        try {
          await getCurrentWindow().startDragging();
        } catch (err) {
          console.error("Error al arrastrar ventana:", err);
        }
      }
    }
  };

  // Doble Clic para Snap Inferior Derecho en monitor activo (deshabilitado en modo embebido)
  const handleDoubleClick = async (e: ReactMouseEvent<HTMLDivElement>) => {
    if (isEmbedded) return;
    const target = e.target as HTMLElement;
    if (!target.closest(".interactive")) {
      try {
        await invoke("snap_to_bottom_right");
      } catch (err) {
        console.error("Error en snap_to_bottom_right:", err);
      }
    }
  };

  const activeColor = extractedColor || media.accentColor || "#21753B";
  const isSmallTaskbar = isEmbedded && targetHeight <= 40;
  const artworkSize = isSmallTaskbar
    ? Math.max(20, Math.min(26, targetHeight - 6))
    : isCompact
      ? Math.max(24, Math.min(34, targetHeight - 12))
      : 52;

  const dynamicStyles = {
    "--accent-color": activeColor,
    "--accent-glow": hexToRgba(activeColor, 0.55),
    "--accent-glass": hexToRgba(activeColor, 0.12),
    "--accent-acrylic": hexToRgba(activeColor, 0.42),
    "--embedded-glow-strong": hexToContrastingGlowRgba(activeColor, 0.48),
    "--embedded-glow-soft": hexToContrastingGlowRgba(activeColor, 0.18),
    "--widget-height": `${targetHeight}px`,
  } as React.CSSProperties;

  const hasActiveMedia = Boolean(
    media.title || media.status === "Playing" || media.status === "Paused"
  );

  const cardClassName = [
    "audio-widget-card",
    isCompact ? "is-compact" : "",
    isEmbedded ? "is-embedded" : "",
    isSmallTaskbar ? "is-small-taskbar" : "",
    isLiquidGlass ? "is-liquid-glass" : "",
    isAcrylic && !isEmbedded ? "is-acrylic" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div
      className={cardClassName}
      style={dynamicStyles}
      onMouseDown={handleMouseDown}
      onDoubleClick={handleDoubleClick}
      onContextMenu={onContextMenu}
    >
      {/* Columna Izquierda: Carátula circular con Wave Spectrum de audio */}
      <div className="widget-col-left">
        <ArtworkSection
          thumbnailBase64={media.thumbnailBase64}
          sourceApp={media.sourceApp}
          accentColor={activeColor}
          title={media.title}
          isPlaying={media.status === "Playing"}
          isEmbedded={isEmbedded}
          size={artworkSize}
          onColorExtracted={(color) => {
            setExtractedColor(color);
            if (onColorExtracted) {
              onColorExtracted(color);
            }
          }}
        />
      </div>

      {/* Columna Derecha: Contenido (En modo compacto se omite la barra de progreso) */}
      <div className="widget-content-section">
        <div className="widget-top-row">
          <TrackInfoMarquee title={media.title} artist={media.artist} />
          <PlaybackControls
            status={media.status}
            disabled={!hasActiveMedia}
            compact={isCompact || isSmallTaskbar}
            onPrevious={onPrevious}
            onTogglePlayPause={onTogglePlayPause}
            onNext={onNext}
          />
        </div>

        {!isCompact && (
          <div className="widget-bottom-row">
            <ProgressBar
              positionSeconds={media.positionSeconds}
              durationSeconds={media.durationSeconds}
              onSeek={onSeek}
            />
          </div>
        )}
      </div>
    </div>
  );
};
