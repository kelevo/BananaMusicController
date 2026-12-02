import React from "react";
import { PlaybackStatus } from "../types/media";

import iconAnterior from "../assets/icons/icono_anterior.svg";
import iconPlay from "../assets/icons/icono_play.svg";
import iconPause from "../assets/icons/icono_pause.svg";
import iconSiguiente from "../assets/icons/icono_siguiente.svg";

interface PlaybackControlsProps {
  status: PlaybackStatus;
  disabled?: boolean;
  compact?: boolean;
  onPrevious: () => void;
  onTogglePlayPause: () => void;
  onNext: () => void;
}

export const PlaybackControls: React.FC<PlaybackControlsProps> = ({
  status,
  disabled = false,
  compact = false,
  onPrevious,
  onTogglePlayPause,
  onNext,
}) => {
  const skipIconSize = compact ? 16 : 22;
  const playIconSize = compact ? 20 : 32;

  return (
    <div className="playback-controls-group">
      <button
        type="button"
        disabled={disabled}
        className="control-action-btn btn-prev interactive"
        title="Canción anterior"
        onClick={(e) => {
          e.stopPropagation();
          if (!disabled) onPrevious();
        }}
      >
        <img
          src={iconAnterior}
          alt="Anterior"
          width={skipIconSize}
          height={skipIconSize}
          draggable={false}
        />
      </button>

      <button
        type="button"
        disabled={disabled}
        className="control-action-btn btn-play-pause interactive"
        title={status === "Playing" ? "Pausar" : "Reproducir"}
        onClick={(e) => {
          e.stopPropagation();
          if (!disabled) onTogglePlayPause();
        }}
      >
        <img
          src={status === "Playing" ? iconPause : iconPlay}
          alt={status === "Playing" ? "Pausar" : "Reproducir"}
          width={playIconSize}
          height={playIconSize}
          draggable={false}
        />
      </button>

      <button
        type="button"
        disabled={disabled}
        className="control-action-btn btn-next interactive"
        title="Siguiente canción"
        onClick={(e) => {
          e.stopPropagation();
          if (!disabled) onNext();
        }}
      >
        <img
          src={iconSiguiente}
          alt="Siguiente"
          width={skipIconSize}
          height={skipIconSize}
          draggable={false}
        />
      </button>
    </div>
  );
};
