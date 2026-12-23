import { Maximize2, Pause, Pin, PinOff, Play, SkipBack, SkipForward } from 'lucide-react';
import { formatDuration } from '../services/api';
import { ArtworkImg } from './ArtworkImg';
import type { PlaybackStateSnapshot } from '../types/music';

interface MiniPlayerProps {
  state: PlaybackStateSnapshot;
  alwaysOnTop: boolean;
  onToggleAlwaysOnTop: () => void;
  onTogglePlay: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onExpand: () => void;
}

export function MiniPlayer({
  state,
  alwaysOnTop,
  onToggleAlwaysOnTop,
  onTogglePlay,
  onNext,
  onPrevious,
  onExpand,
}: MiniPlayerProps) {
  const track = state.currentTrack;
  const isPlaying = state.status === 'playing';
  const pct =
    state.durationMs > 0
      ? Math.min(100, Math.round((state.positionMs / state.durationMs) * 100))
      : 0;

  return (
    <div className="h-screen w-screen pw-ambient-canvas flex items-center justify-center p-4 select-none">
      <div
        data-tauri-drag-region
        className="pw-glass-dock rounded-3xl w-full max-w-md p-4 space-y-3"
      >
        <div data-tauri-drag-region className="flex items-center justify-between">
          <span className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--pw-text-muted)' }}>
            PulseWave Mini
          </span>
          <div className="flex items-center gap-1">
            <button
              onClick={onToggleAlwaysOnTop}
              aria-label={alwaysOnTop ? 'Disable always on top' : 'Enable always on top'}
              title={alwaysOnTop ? 'Always on top: ON' : 'Always on top: OFF'}
              className="pw-focus-ring p-1.5 rounded-xl cursor-pointer"
              style={{
                color: alwaysOnTop ? 'var(--pw-accent)' : 'var(--pw-text-secondary)',
                background: alwaysOnTop ? 'var(--pw-button-highlight)' : 'transparent',
              }}
            >
              {alwaysOnTop ? <Pin className="w-3.5 h-3.5" /> : <PinOff className="w-3.5 h-3.5" />}
            </button>
            <button
              onClick={onExpand}
              aria-label="Expand player"
              title="Expand to full window"
              className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
              style={{ color: 'var(--pw-text-secondary)' }}
            >
              <Maximize2 className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        <div className="flex items-center gap-3.5">
          <div
            className="w-16 h-16 rounded-2xl overflow-hidden shrink-0"
            style={{ border: '1px solid var(--pw-border-glass)' }}
          >
            <ArtworkImg
              src={track?.artworkPath ?? null}
              alt={track?.album ?? 'Album'}
              className="w-full h-full"
            />
          </div>
          <div className="min-w-0 flex-1">
            <div className="text-sm font-bold truncate">
              {track ? track.title : 'Nothing playing'}
            </div>
            <div className="text-xs truncate" style={{ color: 'var(--pw-text-secondary)' }}>
              {track ? track.artist : 'Select a track'}
            </div>
            <div className="text-[11px] mt-1 tabular-nums" style={{ color: 'var(--pw-text-muted)' }}>
              {formatDuration(state.positionMs)} / {formatDuration(state.durationMs)}
            </div>
          </div>
          <div className="flex items-center gap-1">
            <button
              onClick={onPrevious}
              aria-label="Previous track"
              className="pw-focus-ring p-2 rounded-full hover:bg-black/5 cursor-pointer"
            >
              <SkipBack className="w-4 h-4 fill-current" />
            </button>
            <button
              onClick={onTogglePlay}
              aria-label={isPlaying ? 'Pause' : 'Play'}
              className="pw-btn-primary pw-focus-ring w-10 h-10 rounded-full flex items-center justify-center cursor-pointer"
            >
              {isPlaying ? (
                <Pause className="w-4 h-4 fill-current" />
              ) : (
                <Play className="w-4 h-4 fill-current ml-0.5" />
              )}
            </button>
            <button
              onClick={onNext}
              aria-label="Next track"
              className="pw-focus-ring p-2 rounded-full hover:bg-black/5 cursor-pointer"
            >
              <SkipForward className="w-4 h-4 fill-current" />
            </button>
          </div>
        </div>

        <div className="h-1.5 rounded-full overflow-hidden" style={{ background: 'var(--pw-surface-pill)' }}>
          <div
            className="h-full rounded-full transition-all duration-200"
            style={{ width: `${pct}%`, background: 'var(--pw-progress-fill)' }}
          />
        </div>
      </div>
    </div>
  );
}
