import React, { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { FourColorPalette } from "../utils/colorExtractor";
import { AudioBands } from "../types/media";

interface AudioWaveSpectrumProps {
  isPlaying: boolean;
  palette: FourColorPalette;
  size?: number;
  isEmbedded?: boolean;
}

const POINTS_COUNT = 80; // 80 puntos para un trazado suave de las alas y el pellizco central

/**
 * Traza una curva cerrada continua suave que pasa por los puntos generados.
 */
function drawSmoothSpline(ctx: CanvasRenderingContext2D, points: { x: number; y: number }[]) {
  const len = points.length;
  if (len < 3) return;

  ctx.beginPath();
  const firstMid = {
    x: (points[0].x + points[1].x) / 2,
    y: (points[0].y + points[1].y) / 2,
  };
  ctx.moveTo(firstMid.x, firstMid.y);

  for (let i = 1; i < len; i++) {
    const nextIdx = (i + 1) % len;
    const midX = (points[i].x + points[nextIdx].x) / 2;
    const midY = (points[i].y + points[nextIdx].y) / 2;
    ctx.quadraticCurveTo(points[i].x, points[i].y, midX, midY);
  }

  ctx.quadraticCurveTo(points[0].x, points[0].y, firstMid.x, firstMid.y);
  ctx.closePath();
}

export const AudioWaveSpectrum: React.FC<AudioWaveSpectrumProps> = ({
  isPlaying,
  palette,
  size = 52,
  isEmbedded = false,
}) => {
  const canvasSize = Math.round(size * (isEmbedded ? 3.2 : 2.3));
  const baseRadius = size / 2;
  const scaleRatio = (size / 52) * (isEmbedded ? 1.95 : 1.0);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const animFrameIdRef = useRef<number | null>(null);
  const amplitudeRef = useRef<number>(isPlaying ? 1.0 : 0.0);
  const timeRef = useRef<number>(0);

  // Bandas reales de audio recibidas de CoreAudio/WASAPI en Rust
  const bandsRef = useRef<AudioBands>({ bass: 0, mid: 0, treble: 0 });
  const smoothedBassRef = useRef<number>(0);
  const smoothedMidRef = useRef<number>(0);
  const smoothedTrebleRef = useRef<number>(0);

  // Suscripción al stream de análisis espectral WASAPI emitido por Rust (~35 Hz)
  useEffect(() => {
    const unlistenPromise = listen<AudioBands>("audio-bands-update", (event) => {
      if (event.payload) {
        bandsRef.current = event.payload;
      }
    });

    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    // Soporte para densidad de píxeles en pantallas de alta resolución (Retina / 4K)
    const dpr = window.devicePixelRatio || 1;
    canvas.width = canvasSize * dpr;
    canvas.height = canvasSize * dpr;
    ctx.scale(dpr, dpr);

    const center = canvasSize / 2;

    const render = () => {
      const hasAudioActivity =
        isPlaying &&
        (bandsRef.current.bass > 0.01 ||
          bandsRef.current.mid > 0.01 ||
          bandsRef.current.treble > 0.01 ||
          smoothedBassRef.current > 0.01 ||
          smoothedMidRef.current > 0.01 ||
          smoothedTrebleRef.current > 0.01);

      const targetAmp = hasAudioActivity ? 1.0 : 0.0;
      // Interpolación suave de amplitud (bloom al reproducir con audio real, contracción total al pausar o en silencio)
      amplitudeRef.current += (targetAmp - amplitudeRef.current) * 0.14;
      const currentAmp = amplitudeRef.current;

      // Si está en pausa o en silencio y la amplitud ya se replegó, limpiar y detener dibujo
      if (!hasAudioActivity && currentAmp < 0.008) {
        amplitudeRef.current = 0;
        smoothedBassRef.current = 0;
        smoothedMidRef.current = 0;
        smoothedTrebleRef.current = 0;
        ctx.clearRect(0, 0, canvasSize, canvasSize);
        if (!isPlaying) {
          animFrameIdRef.current = null;
          return;
        }
        animFrameIdRef.current = requestAnimationFrame(render);
        return;
      }

      ctx.clearRect(0, 0, canvasSize, canvasSize);

      // Suavizado asimétrico por banda (subida rápida, caída ágil para que bajen entre golpes)
      const targetBass = isPlaying ? bandsRef.current.bass : 0;
      const targetMid = isPlaying ? bandsRef.current.mid : 0;
      const targetTreble = isPlaying ? bandsRef.current.treble : 0;

      const bassRate = targetBass > smoothedBassRef.current ? 0.52 : 0.30;
      const midRate = targetMid > smoothedMidRef.current ? 0.48 : 0.28;
      const trebleRate = targetTreble > smoothedTrebleRef.current ? 0.50 : 0.32;

      smoothedBassRef.current += (targetBass - smoothedBassRef.current) * bassRate;
      smoothedMidRef.current += (targetMid - smoothedMidRef.current) * midRate;
      smoothedTrebleRef.current += (targetTreble - smoothedTrebleRef.current) * trebleRate;

      // Curva de potencia (gamma ~1.45) para reservar la máxima apertura solo a picos reales
      const bass = Math.pow(Math.max(0, smoothedBassRef.current), 1.45);
      const mid = Math.pow(Math.max(0, smoothedMidRef.current), 1.38);
      const treble = Math.pow(Math.max(0, smoothedTrebleRef.current), 1.35);

      // Energía diferenciada por capa (multi-banda)
      const energyOuter = bass;
      const energyMiddle = Math.min(1, bass * 0.6 + mid * 0.45);
      const energyInner = Math.min(1, mid * 0.55 + treble * 0.5);

      // Sin respiración falsa en silencio: cuando no hay audio, la energía es 0
      const subtleBreath = 0.0;

      // =========================================================================
      // ESPECTRO DE ONDAS INSPIRADO EN AFTER EFFECTS (SIMETRÍA BILATERAL LÍQUIDA):
      // - 2 Alas laterales simétricas que suben y bajan dinámicamente con el ritmo.
      // - Capa exterior: golpe de bajo/bombo; intermedia: bajo+medios; interior: medios+agudos.
      // =========================================================================

      const calculateWingRadius = (
        angle: number,
        baseOffset: number,
        layerScale: number,
        layerEnergy: number
      ): number => {
        const phi = Math.acos(Math.max(-1, Math.min(1, -Math.sin(angle))));

        // 1. Ala superior prominente con pico centrado en ~48° (0.84 rad)
        const wingCenter = 0.84;
        const wingWidth = 0.40;
        let wing = Math.exp(-Math.pow((phi - wingCenter) / wingWidth, 2));

        // 2. Pérdida y pellizco en el centro superior (tiende a 0 cuando phi -> 0)
        wing *= Math.tanh(phi / 0.28);

        // 3. Amortiguación lateral e inferior
        const bottomSubtle =
          phi > Math.PI / 2 ? 0.08 * Math.pow(Math.sin(phi - Math.PI / 2), 2) : 0.0;

        const shapeProfile = wing + bottomSubtle;

        const maxAmp =
          (1.8 * subtleBreath + 18.5 * layerEnergy) * layerScale * currentAmp * scaleRatio;
        const delta = shapeProfile * maxAmp;

        return baseRadius + baseOffset * scaleRatio + delta;
      };

      // -------------------------------------------------------------------------
      // CAPA 1: EXTERIOR (Color 2: waveOuter) - Impulsada por transitorios de bajo
      // -------------------------------------------------------------------------
      const pointsLayer1: { x: number; y: number }[] = [];
      const baseOffset1 = 3.0;
      for (let i = 0; i < POINTS_COUNT; i++) {
        const angle = (i / POINTS_COUNT) * (Math.PI * 2);
        const r = calculateWingRadius(angle, baseOffset1, 1.0, energyOuter);
        pointsLayer1.push({
          x: center + Math.cos(angle) * r,
          y: center + Math.sin(angle) * r,
        });
      }

      ctx.save();
      ctx.fillStyle = palette.waveOuter;
      ctx.globalAlpha = Math.min(1.0, 0.92 * currentAmp);
      ctx.shadowColor = palette.waveOuter;
      ctx.shadowBlur = (5 + 12 * energyOuter) * currentAmp;
      drawSmoothSpline(ctx, pointsLayer1);
      ctx.fill();
      ctx.restore();

      // -------------------------------------------------------------------------
      // CAPA 2: INTERMEDIA (Color 3: waveMiddle) - Combinación de bajos + medios
      // -------------------------------------------------------------------------
      const pointsLayer2: { x: number; y: number }[] = [];
      const baseOffset2 = 2.0;
      for (let i = 0; i < POINTS_COUNT; i++) {
        const angle = (i / POINTS_COUNT) * (Math.PI * 2);
        const r = calculateWingRadius(angle, baseOffset2, 0.78, energyMiddle);
        pointsLayer2.push({
          x: center + Math.cos(angle) * r,
          y: center + Math.sin(angle) * r,
        });
      }

      ctx.save();
      ctx.fillStyle = palette.waveMiddle;
      ctx.globalAlpha = Math.min(1.0, 0.96 * currentAmp);
      ctx.shadowColor = palette.waveMiddle;
      ctx.shadowBlur = (4 + 8 * energyMiddle) * currentAmp;
      drawSmoothSpline(ctx, pointsLayer2);
      ctx.fill();
      ctx.restore();

      // -------------------------------------------------------------------------
      // CAPA 3: INTERIOR (Color 4: waveInner) - Combinación de medios + agudos
      // -------------------------------------------------------------------------
      const pointsLayer3: { x: number; y: number }[] = [];
      const baseOffset3 = 0.9;
      for (let i = 0; i < POINTS_COUNT; i++) {
        const angle = (i / POINTS_COUNT) * (Math.PI * 2);
        const r = calculateWingRadius(angle, baseOffset3, 0.56, energyInner);
        pointsLayer3.push({
          x: center + Math.cos(angle) * r,
          y: center + Math.sin(angle) * r,
        });
      }

      ctx.save();
      ctx.fillStyle = palette.waveInner;
      ctx.globalAlpha = Math.min(1.0, 1.0 * currentAmp);
      drawSmoothSpline(ctx, pointsLayer3);
      ctx.fill();
      ctx.restore();

      animFrameIdRef.current = requestAnimationFrame(render);
    };

    // Iniciar renderizado
    animFrameIdRef.current = requestAnimationFrame(render);

    return () => {
      if (animFrameIdRef.current !== null) {
        cancelAnimationFrame(animFrameIdRef.current);
        animFrameIdRef.current = null;
      }
    };
  }, [isPlaying, palette, size, isEmbedded]);

  return (
    <canvas
      ref={canvasRef}
      className="artwork-spectrum-canvas"
      style={{
        width: `${canvasSize}px`,
        height: `${canvasSize}px`,
      }}
    />
  );
};
