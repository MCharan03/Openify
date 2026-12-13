import { Minimize2, Pause, Play, SkipBack, SkipForward } from 'lucide-react';
import { formatDuration } from '../services/api';
import { ArtworkImg } from './ArtworkImg';
import type { PlaybackStateSnapshot } from '../types/music';

interface NowPlayingFullProps {
  open: boolean;
  state: PlaybackStateSnapshot;
  onClose: () => void;
  onTogglePlay: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onSeek: (ms: number) => void;
}

export function NowPlayingFull({
  open,
  state,
  onClose,
  onTogglePlay,
  onNext,
  onPrevious,
  onSeek,
}: NowPlayingFullProps) {
  if (!open) return null;

  const track = state.currentTrack;
  const isPlaying = state.status === 'playing';
  const duration = Math.max(state.durationMs, 1);

  return (
    <div className="fixed inset-0 z-50 bg-zinc-950/98 backdrop-blur-xl flex flex-col items-center justify-center p-8">
      <button
        onClick={onClose}
        aria-label="Exit full screen"
        className="absolute top-6 right-6 p-2 rounded-lg bg-zinc-900 text-zinc-300 hover:text-white border border-zinc-800"
      >
        <Minimize2 className="w-5 h-5" />
      </button>

      <div className="w-full max-w-lg flex flex-col items-center text-center space-y-6">
        <div className="w-72 h-72 rounded-2xl border border-zinc-800 overflow-hidden shadow-2xl">
          <ArtworkImg
            src={track?.artworkPath ?? null}
            alt={track?.album ?? 'Album'}
            className="w-full h-full object-cover"
            iconClassName="w-20 h-20 text-zinc-700"
          />
        </div>

        <div>
          <h2 className="text-2xl font-bold text-zinc-100">{track?.title ?? 'Nothing playing'}</h2>
          <p className="text-sm text-zinc-400 mt-1">
            {track ? `${track.artist} • ${track.album}` : 'Select a track'}
          </p>
        </div>

        {/* Real-time 16-band spectrum visualizer */}
        <div className="w-full h-14 flex items-end justify-center gap-1.5 px-6">
          {(state.spectrum.length ? state.spectrum : Array(16).fill(0)).map((val, i) => (
            <div
              key={i}
              className="flex-1 bg-emerald-400/80 rounded-t transition-all duration-100"
              style={{ height: `${Math.max(8, Math.round((val / 255) * 100))}%` }}
            />
          ))}
        </div>

        <div className="w-full flex items-center gap-3 text-xs text-zinc-400 tabular-nums">
          <span className="w-10 text-right">{formatDuration(state.positionMs)}</span>
          <input
            type="range"
            min={0}
            max={duration}
            value={Math.min(state.positionMs, duration)}
            onChange={(e) => onSeek(Number(e.target.value))}
            className="flex-1 accent-emerald-400"
          />
          <span className="w-10">{formatDuration(state.durationMs)}</span>
        </div>

        <div className="flex items-center gap-6">
          <button onClick={onPrevious} className="p-2 text-zinc-300 hover:text-white">
            <SkipBack className="w-7 h-7 fill-current" />
          </button>
          <button
            onClick={onTogglePlay}
            className="w-14 h-14 rounded-full bg-emerald-500 text-zinc-950 flex items-center justify-center hover:bg-emerald-400"
          >
            {isPlaying ? (
              <Pause className="w-6 h-6 fill-current" />
            ) : (
              <Play className="w-6 h-6 fill-current ml-0.5" />
            )}
          </button>
          <button onClick={onNext} className="p-2 text-zinc-300 hover:text-white">
            <SkipForward className="w-7 h-7 fill-current" />
          </button>
        </div>
      </div>
    </div>
  );
}
