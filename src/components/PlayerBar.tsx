import {
  ListOrdered,
  Loader2,
  Maximize2,
  Mic2,
  Pause,
  PictureInPicture2,
  Play,
  Repeat,
  Repeat1,
  Shuffle,
  SkipBack,
  SkipForward,
  Sliders,
  Volume2,
  VolumeX,
} from 'lucide-react';
import { formatDuration } from '../services/api';
import { ArtworkImg } from './ArtworkImg';
import type { PlaybackStateSnapshot } from '../types/music';

interface PlayerBarProps {
  state: PlaybackStateSnapshot;
  queueOpen: boolean;
  eqOpen: boolean;
  lyricsOpen: boolean;
  onTogglePlay: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onSeek: (ms: number) => void;
  onVolumeChange: (vol: number) => void;
  onToggleMute: () => void;
  onToggleShuffle: () => void;
  onCycleRepeat: () => void;
  onToggleQueue: () => void;
  onToggleEq: () => void;
  onToggleLyrics: () => void;
  onOpenFull: () => void;
  onToggleMini: () => void;
}

export function PlayerBar({
  state,
  queueOpen,
  eqOpen,
  lyricsOpen,
  onTogglePlay,
  onNext,
  onPrevious,
  onSeek,
  onVolumeChange,
  onToggleMute,
  onToggleShuffle,
  onCycleRepeat,
  onToggleQueue,
  onToggleEq,
  onToggleLyrics,
  onOpenFull,
  onToggleMini,
}: PlayerBarProps) {
  const track = state.currentTrack;
  const isPlaying = state.status === 'playing';
  const duration = Math.max(state.durationMs, 1);

  return (
    <footer className="h-20 bg-zinc-950/95 border-t border-zinc-800/80 px-4 flex items-center justify-between gap-4 shrink-0">
      <div className="flex items-center gap-3 w-1/4 min-w-[180px]">
        <button
          onClick={onOpenFull}
          title="Open Full-Screen Now Playing"
          className="relative group shrink-0"
        >
          <ArtworkImg
            src={track?.artworkPath ?? null}
            alt={track?.album ?? 'Album art'}
            className="w-12 h-12 rounded-md object-cover shadow"
            iconClassName="w-5 h-5 text-zinc-600"
          />
          <div className="absolute inset-0 bg-black/50 opacity-0 group-hover:opacity-100 rounded-md flex items-center justify-center transition-opacity">
            <Maximize2 className="w-4 h-4 text-white" />
          </div>
        </button>
        <div className="min-w-0">
          <div className="text-sm font-medium text-zinc-100 truncate flex items-center gap-1.5">
            <span>{track ? track.title : 'Nothing playing'}</span>
            {state.buffering && <Loader2 className="w-3.5 h-3.5 text-emerald-400 animate-spin shrink-0" />}
          </div>
          <div className="text-xs text-zinc-400 truncate">
            {track ? track.artist : 'Select a track to start'}
          </div>
        </div>
      </div>

      <div className="flex flex-col items-center gap-1.5 flex-1 max-w-xl">
        <div className="flex items-center gap-4">
          <button
            onClick={onToggleShuffle}
            aria-label="Toggle shuffle"
            className={`p-1.5 rounded-full transition-colors ${
              state.shuffle ? 'text-emerald-400' : 'text-zinc-400 hover:text-zinc-100'
            }`}
          >
            <Shuffle className="w-4 h-4" />
          </button>
          <button
            onClick={onPrevious}
            aria-label="Previous track"
            className="p-1.5 text-zinc-300 hover:text-white transition-colors"
          >
            <SkipBack className="w-5 h-5 fill-current" />
          </button>
          <button
            onClick={onTogglePlay}
            aria-label={isPlaying ? 'Pause' : 'Play'}
            className="w-9 h-9 rounded-full bg-zinc-100 text-zinc-950 hover:scale-105 transition-transform flex items-center justify-center"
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
            className="p-1.5 text-zinc-300 hover:text-white transition-colors"
          >
            <SkipForward className="w-5 h-5 fill-current" />
          </button>
          <button
            onClick={onCycleRepeat}
            aria-label="Cycle repeat mode"
            className={`p-1.5 rounded-full transition-colors ${
              state.repeat !== 'off' ? 'text-emerald-400' : 'text-zinc-400 hover:text-zinc-100'
            }`}
          >
            {state.repeat === 'one' ? (
              <Repeat1 className="w-4 h-4" />
            ) : (
              <Repeat className="w-4 h-4" />
            )}
          </button>
        </div>

        <div className="w-full flex items-center gap-2 text-[11px] text-zinc-400 tabular-nums">
          <span className="w-10 text-right">{formatDuration(state.positionMs)}</span>
          <input
            type="range"
            min={0}
            max={duration}
            value={Math.min(state.positionMs, duration)}
            onChange={(e) => onSeek(Number(e.target.value))}
            aria-label="Seek position"
            className="flex-1 h-1 accent-emerald-400 cursor-pointer bg-zinc-800 rounded-lg"
          />
          <span className="w-10">{formatDuration(state.durationMs)}</span>
        </div>
      </div>

      <div className="flex items-center justify-end gap-2 w-1/4 min-w-[220px]">
        <button
          onClick={onToggleLyrics}
          aria-label="Toggle lyrics"
          title="Lyrics (Ctrl+L)"
          className={`p-1.5 rounded-md transition-colors ${
            lyricsOpen ? 'text-emerald-400 bg-zinc-800' : 'text-zinc-400 hover:text-zinc-100'
          }`}
        >
          <Mic2 className="w-4 h-4" />
        </button>
        <button
          onClick={onToggleEq}
          aria-label="Toggle equalizer"
          title="Equalizer & DSP (Ctrl+E)"
          className={`p-1.5 rounded-md transition-colors ${
            eqOpen ? 'text-emerald-400 bg-zinc-800' : 'text-zinc-400 hover:text-zinc-100'
          }`}
        >
          <Sliders className="w-4 h-4" />
        </button>
        <button
          onClick={onToggleQueue}
          aria-label="Toggle queue"
          title="Queue"
          className={`p-1.5 rounded-md transition-colors ${
            queueOpen ? 'text-emerald-400 bg-zinc-800' : 'text-zinc-400 hover:text-zinc-100'
          }`}
        >
          <ListOrdered className="w-4 h-4" />
        </button>
        <button
          onClick={onToggleMini}
          aria-label="Toggle mini player"
          title="Compact Mini-Player (Ctrl+M)"
          className="p-1.5 rounded-md text-zinc-400 hover:text-zinc-100 transition-colors"
        >
          <PictureInPicture2 className="w-4 h-4" />
        </button>
        <button
          onClick={onToggleMute}
          aria-label={state.muted ? 'Unmute' : 'Mute'}
          className="p-1.5 text-zinc-400 hover:text-zinc-100 transition-colors"
        >
          {state.muted || state.volume === 0 ? (
            <VolumeX className="w-4 h-4" />
          ) : (
            <Volume2 className="w-4 h-4" />
          )}
        </button>
        <input
          type="range"
          min={0}
          max={1}
          step={0.01}
          value={state.muted ? 0 : state.volume}
          onChange={(e) => onVolumeChange(Number(e.target.value))}
          aria-label="Volume"
          className="w-20 h-1 accent-emerald-400 cursor-pointer bg-zinc-800 rounded-lg"
        />
      </div>
    </footer>
  );
}
