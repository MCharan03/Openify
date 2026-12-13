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
    <aside className="w-80 bg-zinc-950 border-l border-zinc-800/80 flex flex-col shrink-0">
      <div className="h-14 px-4 flex items-center justify-between border-b border-zinc-800/60">
        <span className="text-sm font-semibold text-zinc-100">Playback Queue ({queue.length})</span>
        <button
          onClick={onClose}
          aria-label="Close queue"
          className="p-1 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
      <div className="flex-1 overflow-y-auto p-2 space-y-1">
        {queue.length === 0 ? (
          <p className="text-xs text-zinc-500 text-center py-8">Queue is empty.</p>
        ) : (
          queue.map((t, idx) => {
            const active = idx === currentIndex;
            return (
              <button
                key={`${t.id}-${idx}`}
                onClick={() => onSelectIndex(idx)}
                className={`w-full flex items-center justify-between gap-2 px-3 py-2 rounded-lg text-left transition-colors ${
                  active ? 'bg-zinc-800 text-emerald-400' : 'hover:bg-zinc-900 text-zinc-200'
                }`}
              >
                <div className="flex items-center gap-2.5 min-w-0">
                  <Play className={`w-3 h-3 shrink-0 ${active ? 'fill-current' : 'opacity-40'}`} />
                  <div className="min-w-0">
                    <div className="text-xs font-medium truncate">{t.title}</div>
                    <div className="text-[11px] text-zinc-400 truncate">{t.artist}</div>
                  </div>
                </div>
                <span className="text-[11px] text-zinc-500 tabular-nums shrink-0">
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
