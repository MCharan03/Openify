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
    <footer
      aria-label="Playback dock"
      className="pw-glass-dock rounded-[22px] h-20 px-4 flex items-center justify-between gap-4 shrink-0"
    >
      {/* Track summary */}
      <div className="flex items-center gap-3 w-[29%] min-w-[200px]">
        <button
          onClick={onOpenFull}
          aria-label="Open full screen now playing"
          className="pw-focus-ring w-12 h-12 rounded-2xl overflow-hidden shrink-0 shadow-sm cursor-pointer transition-transform hover:scale-[1.03]"
          style={{ border: '1px solid var(--pw-border-glass)' }}
        >
          <ArtworkImg
            src={track?.artworkPath ?? null}
            alt={track?.album ?? 'No track'}
            className="w-full h-full"
          />
        </button>
        <div className="min-w-0 flex-1">
          <div className="text-[13px] font-semibold truncate" style={{ color: 'var(--pw-text-primary)' }}>
            {track ? track.title : 'Nothing playing'}
          </div>
          <div className="text-xs truncate flex items-center gap-1.5" style={{ color: 'var(--pw-text-secondary)' }}>
            <span className="truncate">{track ? track.artist : 'Choose a track to begin'}</span>
            {track && (
              <span
                className="pw-glass-pill px-1.5 py-0.5 rounded-full text-[10px] font-medium uppercase shrink-0"
                style={{ color: 'var(--pw-accent)' }}
              >
                {track.sourceKind === 'local' ? 'Native DSP' : track.sourceKind}
              </span>
            )}
          </div>
          {state.buffering && (
            <div className="text-[11px] flex items-center gap-1 mt-0.5" style={{ color: 'var(--pw-accent)' }}>
              <Loader2 className="w-3 h-3 animate-spin" />
              <span>Buffering stream...</span>
            </div>
          )}
          {state.lastError && (
            <div className="text-[11px] text-rose-600 truncate">{state.lastError}</div>
          )}
        </div>
      </div>

      {/* Transport & Scrubber */}
      <div className="flex flex-col items-center gap-1.5 flex-1 max-w-xl">
        <div className="flex items-center gap-3.5">
          <button
            onClick={onToggleShuffle}
            aria-label="Toggle shuffle"
            aria-pressed={state.shuffle}
            className="pw-focus-ring p-1.5 rounded-full cursor-pointer transition-colors"
            style={{
              color: state.shuffle ? 'var(--pw-accent)' : 'var(--pw-text-muted)',
              background: state.shuffle ? 'var(--pw-button-highlight)' : 'transparent',
            }}
          >
            <Shuffle className="w-4 h-4" />
          </button>

          <button
            onClick={onPrevious}
            aria-label="Previous track"
            className="pw-focus-ring p-1.5 rounded-full hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-primary)' }}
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
            className="pw-focus-ring p-1.5 rounded-full hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-primary)' }}
          >
            <SkipForward className="w-4 h-4 fill-current" />
          </button>

          <button
            onClick={onCycleRepeat}
            aria-label={`Repeat mode ${state.repeat}`}
            className="pw-focus-ring p-1.5 rounded-full cursor-pointer transition-colors"
            style={{
              color: state.repeat !== 'off' ? 'var(--pw-accent)' : 'var(--pw-text-muted)',
              background: state.repeat !== 'off' ? 'var(--pw-button-highlight)' : 'transparent',
            }}
          >
            {state.repeat === 'one' ? <Repeat1 className="w-4 h-4" /> : <Repeat className="w-4 h-4" />}
          </button>
        </div>

        <div className="w-full flex items-center gap-2.5 text-[11px] tabular-nums" style={{ color: 'var(--pw-text-muted)' }}>
          <span className="w-9 text-right">{formatDuration(state.positionMs)}</span>
          <input
            type="range"
            min={0}
            max={duration}
            value={Math.min(state.positionMs, duration)}
            onChange={(e) => onSeek(Number(e.target.value))}
            aria-label="Seek position"
            className="pw-slider flex-1 h-1.5 rounded-full"
          />
          <span className="w-9">{formatDuration(state.durationMs)}</span>
        </div>
      </div>

      {/* Right Utility Controls */}
      <div className="flex items-center justify-end gap-1.5 w-[29%] min-w-[200px]">
        <button
          onClick={onToggleLyrics}
          aria-label="Toggle lyrics"
          aria-pressed={lyricsOpen}
          title="Lyrics"
          className="pw-focus-ring p-2 rounded-xl cursor-pointer"
          style={{
            color: lyricsOpen ? 'var(--pw-accent)' : 'var(--pw-text-secondary)',
            background: lyricsOpen ? 'var(--pw-button-highlight)' : 'transparent',
          }}
        >
          <Mic2 className="w-4 h-4" />
        </button>

        <button
          onClick={onToggleEq}
          aria-label="Toggle equalizer"
          aria-pressed={eqOpen}
          title="Equalizer & DSP"
          className="pw-focus-ring p-2 rounded-xl cursor-pointer"
          style={{
            color: eqOpen ? 'var(--pw-accent)' : 'var(--pw-text-secondary)',
            background: eqOpen ? 'var(--pw-button-highlight)' : 'transparent',
          }}
        >
          <Sliders className="w-4 h-4" />
        </button>

        <button
          onClick={onToggleQueue}
          aria-label="Toggle queue"
          aria-pressed={queueOpen}
          title="Playback Queue"
          className="pw-focus-ring p-2 rounded-xl cursor-pointer"
          style={{
            color: queueOpen ? 'var(--pw-accent)' : 'var(--pw-text-secondary)',
            background: queueOpen ? 'var(--pw-button-highlight)' : 'transparent',
          }}
        >
          <ListOrdered className="w-4 h-4" />
        </button>

        <button
          onClick={onToggleMini}
          aria-label="Mini player"
          title="Compact Mini-Player"
          className="pw-focus-ring p-2 rounded-xl hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <PictureInPicture2 className="w-4 h-4" />
        </button>

        <button
          onClick={onOpenFull}
          aria-label="Full screen now playing"
          title="Full-Screen Now Playing"
          className="pw-focus-ring p-2 rounded-xl hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <Maximize2 className="w-4 h-4" />
        </button>

        <div className="flex items-center gap-1.5 pl-1">
          <button
            onClick={onToggleMute}
            aria-label={state.muted ? 'Unmute' : 'Mute'}
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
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
            className="pw-slider w-20 h-1.5 rounded-full"
          />
        </div>
      </div>
    </footer>
  );
}
