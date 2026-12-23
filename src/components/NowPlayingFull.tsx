import { ListOrdered, Mic2, Minimize2, Pause, Play, SkipBack, SkipForward } from 'lucide-react';
import { formatDuration } from '../services/api';
import { ArtworkImg } from './ArtworkImg';
import type { LyricsResult, PlaybackStateSnapshot } from '../types/music';

interface NowPlayingFullProps {
  open: boolean;
  state: PlaybackStateSnapshot;
  lyrics?: LyricsResult | null;
  onClose: () => void;
  onTogglePlay: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onSeek: (ms: number) => void;
  onOpenQueue?: () => void;
  onOpenLyrics?: () => void;
}

export function NowPlayingFull({
  open,
  state,
  lyrics,
  onClose,
  onTogglePlay,
  onNext,
  onPrevious,
  onSeek,
  onOpenQueue,
  onOpenLyrics,
}: NowPlayingFullProps) {
  if (!open) return null;

  const track = state.currentTrack;
  const isPlaying = state.status === 'playing';
  const duration = Math.max(state.durationMs, 1);

  let activeLine: string | null = null;
  if (lyrics?.syncedLines.length) {
    for (const line of lyrics.syncedLines) {
      if (line.timeMs <= state.positionMs) {
        activeLine = line.text;
      } else {
        break;
      }
    }
  }

  return (
    <div
      role="dialog"
      aria-label="Full screen now playing"
      className="fixed inset-0 z-50 pw-ambient-canvas flex flex-col items-center justify-center p-8"
    >
      <div className="absolute top-5 right-5 flex items-center gap-2">
        {onOpenLyrics && (
          <button
            onClick={() => {
              onClose();
              onOpenLyrics();
            }}
            className="pw-glass-panel pw-focus-ring px-3 py-2 rounded-full text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
          >
            <Mic2 className="w-3.5 h-3.5" />
            <span>Lyrics</span>
          </button>
        )}
        {onOpenQueue && (
          <button
            onClick={() => {
              onClose();
              onOpenQueue();
            }}
            className="pw-glass-panel pw-focus-ring px-3 py-2 rounded-full text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
          >
            <ListOrdered className="w-3.5 h-3.5" />
            <span>Queue ({state.queue.length})</span>
          </button>
        )}
        <button
          onClick={onClose}
          aria-label="Exit full screen"
          className="pw-glass-panel pw-focus-ring p-2.5 rounded-full cursor-pointer"
        >
          <Minimize2 className="w-4 h-4" />
        </button>
      </div>

      <div className="w-full max-w-xl flex flex-col items-center text-center space-y-6">
        <div
          className="w-72 h-72 rounded-[32px] overflow-hidden shadow-2xl"
          style={{ border: '1px solid var(--pw-border-glass)' }}
        >
          <ArtworkImg
            src={track?.artworkPath ?? null}
            alt={track?.album ?? 'Album'}
            className="w-full h-full"
          />
        </div>

        <div className="space-y-1.5 max-w-md">
          <h2 className="text-2xl font-bold tracking-tight truncate">
            {track ? track.title : 'Nothing playing'}
          </h2>
          <p className="text-sm font-medium truncate" style={{ color: 'var(--pw-text-secondary)' }}>
            {track ? `${track.artist} · ${track.album}` : 'Select a track from your library'}
          </p>
          {track && (
            <div className="flex items-center justify-center gap-2 pt-1 text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
              <span className="pw-glass-pill px-2.5 py-0.5 rounded-full uppercase font-semibold">
                {track.sourceKind}
              </span>
              {track.codec && (
                <span className="pw-glass-pill px-2.5 py-0.5 rounded-full uppercase">
                  {track.codec} {track.sampleRate ? `${Math.round(track.sampleRate / 1000)}kHz` : ''}
                </span>
              )}
            </div>
          )}
        </div>

        {/* Synchronized Active Lyric Pill */}
        {activeLine && (
          <div
            className="pw-glass-panel px-5 py-2.5 rounded-2xl text-sm font-semibold max-w-lg"
            style={{ color: 'var(--pw-accent)' }}
          >
            {activeLine}
          </div>
        )}

        {/* Subtle Spectrum Bar */}
        <div className="w-64 h-8 flex items-end justify-center gap-1" aria-hidden="true">
          {state.spectrum.slice(0, 16).map((v, idx) => (
            <div
              key={idx}
              className="w-2 rounded-full transition-all duration-100"
              style={{
                height: `${Math.max(14, Math.min(100, (v / 255) * 100))}%`,
                background: 'var(--pw-accent)',
                opacity: 0.45,
              }}
            />
          ))}
        </div>

        <div className="pw-glass-dock rounded-3xl p-5 w-full space-y-4">
          <div className="flex items-center gap-3 text-xs tabular-nums" style={{ color: 'var(--pw-text-muted)' }}>
            <span className="w-10 text-right">{formatDuration(state.positionMs)}</span>
            <input
              type="range"
              min={0}
              max={duration}
              value={Math.min(state.positionMs, duration)}
              onChange={(e) => onSeek(Number(e.target.value))}
              aria-label="Full screen seek bar"
              className="pw-slider flex-1 h-1.5 rounded-full"
            />
            <span className="w-10">{formatDuration(state.durationMs)}</span>
          </div>

          <div className="flex items-center justify-center gap-7">
            <button
              onClick={onPrevious}
              aria-label="Previous"
              className="pw-focus-ring p-2.5 rounded-full hover:bg-black/5 cursor-pointer"
            >
              <SkipBack className="w-6 h-6 fill-current" />
            </button>
            <button
              onClick={onTogglePlay}
              aria-label={isPlaying ? 'Pause' : 'Play'}
              className="pw-btn-primary pw-focus-ring w-14 h-14 rounded-full flex items-center justify-center cursor-pointer"
            >
              {isPlaying ? (
                <Pause className="w-6 h-6 fill-current" />
              ) : (
                <Play className="w-6 h-6 fill-current ml-0.5" />
              )}
            </button>
            <button
              onClick={onNext}
              aria-label="Next"
              className="pw-focus-ring p-2.5 rounded-full hover:bg-black/5 cursor-pointer"
            >
              <SkipForward className="w-6 h-6 fill-current" />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
