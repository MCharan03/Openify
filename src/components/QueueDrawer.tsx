import { Play, X } from 'lucide-react';
import { formatDuration } from '../services/api';
import type { Track } from '../types/music';

interface QueueDrawerProps {
  open: boolean;
  queue: Track[];
  currentIndex: number | null;
  onClose: () => void;
  onSelectIndex: (idx: number) => void;
}

export function QueueDrawer({
  open,
  queue,
  currentIndex,
  onClose,
  onSelectIndex,
}: QueueDrawerProps) {
  if (!open) return null;

  return (
    <aside
      aria-label="Playback queue"
      className="pw-glass-panel rounded-3xl w-80 flex flex-col shrink-0 overflow-hidden"
    >
      <div
        className="h-13 px-4 flex items-center justify-between border-b"
        style={{ borderColor: 'var(--pw-border-subtle)' }}
      >
        <span className="text-sm font-semibold">Playback Queue ({queue.length})</span>
        <button
          onClick={onClose}
          aria-label="Close queue"
          className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-2.5 space-y-1">
        {queue.length === 0 ? (
          <p className="text-xs text-center py-10" style={{ color: 'var(--pw-text-muted)' }}>
            Queue is empty. Select a track to start listening.
          </p>
        ) : (
          queue.map((t, idx) => {
            const active = idx === currentIndex;
            return (
              <button
                key={`${t.id}-${idx}`}
                onClick={() => onSelectIndex(idx)}
                className="pw-focus-ring w-full flex items-center justify-between gap-2 px-3 py-2 rounded-2xl text-left transition-all cursor-pointer"
                style={{
                  background: active ? 'var(--pw-nav-active)' : 'transparent',
                  color: active ? 'var(--pw-accent)' : 'var(--pw-text-primary)',
                }}
              >
                <div className="min-w-0 flex-1">
                  <div className="text-xs font-semibold truncate flex items-center gap-1.5">
                    {active && <Play className="w-3 h-3 fill-current shrink-0" />}
                    <span className="truncate">{t.title}</span>
                  </div>
                  <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-muted)' }}>
                    {t.artist}
                  </div>
                </div>
                <span className="text-[11px] tabular-nums shrink-0" style={{ color: 'var(--pw-text-muted)' }}>
                  {formatDuration(t.durationMs)}
                </span>
              </button>
            );
          })
        )}
      </div>
    </aside>
  );
}
