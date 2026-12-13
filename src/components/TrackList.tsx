import { Disc3, Heart, Play } from 'lucide-react';
import { formatDuration, resolveArtworkSrc } from '../services/api';
import type { Track } from '../types/music';

interface TrackListProps {
  tracks: Track[];
  currentTrackId?: number | null;
  loading?: boolean;
  emptyMessage?: string;
  onPlayTrack: (tracks: Track[], index: number) => void;
  onToggleLike: (trackId: number) => void;
  onOpenAlbum?: (album: string, artist: string) => void;
  onOpenArtist?: (artist: string) => void;
}

export function TrackList({
  tracks,
  currentTrackId,
  loading,
  emptyMessage = 'No tracks found.',
  onPlayTrack,
  onToggleLike,
  onOpenAlbum,
  onOpenArtist,
}: TrackListProps) {
  if (loading) {
    return (
      <div className="space-y-2 animate-pulse">
        {Array.from({ length: 6 }).map((_, idx) => (
          <div key={idx} className="h-12 rounded-lg bg-zinc-900/70" />
        ))}
      </div>
    );
  }

  if (tracks.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center py-16 text-center border border-dashed border-zinc-800 rounded-xl bg-zinc-900/30">
        <Disc3 className="w-10 h-10 text-zinc-600 mb-3" />
        <p className="text-sm text-zinc-400">{emptyMessage}</p>
      </div>
    );
  }

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left border-collapse">
        <thead>
          <tr className="border-b border-zinc-800/80 text-xs uppercase tracking-wider text-zinc-500">
            <th className="py-2.5 px-3 w-10">#</th>
            <th className="py-2.5 px-3">Title</th>
            <th className="py-2.5 px-3 hidden md:table-cell">Album</th>
            <th className="py-2.5 px-3 hidden sm:table-cell w-20">Format</th>
            <th className="py-2.5 px-3 w-12"></th>
            <th className="py-2.5 px-3 w-16 text-right">Time</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-zinc-900/60">
          {tracks.map((track, index) => {
            const isCurrent = currentTrackId === track.id;
            const art = resolveArtworkSrc(track.artworkPath);
            return (
              <tr
                key={`${track.id}-${track.filePath}`}
                onDoubleClick={() => onPlayTrack(tracks, index)}
                className={`group hover:bg-zinc-900/80 transition-colors cursor-pointer ${
                  isCurrent ? 'bg-zinc-900/90' : ''
                }`}
              >
                <td className="py-2 px-3 text-xs text-zinc-500">
                  <button
                    onClick={() => onPlayTrack(tracks, index)}
                    aria-label={`Play ${track.title}`}
                    className="w-6 h-6 flex items-center justify-center rounded-full group-hover:bg-emerald-500 group-hover:text-zinc-950 transition-colors"
                  >
                    <span className="group-hover:hidden">{index + 1}</span>
                    <Play className="w-3.5 h-3.5 hidden group-hover:block fill-current" />
                  </button>
                </td>
                <td className="py-2 px-3">
                  <div className="flex items-center gap-3 min-w-0">
                    {art ? (
                      <img
                        src={art}
                        alt={track.album}
                        className="w-9 h-9 rounded object-cover shrink-0 bg-zinc-800"
                      />
                    ) : (
                      <div className="w-9 h-9 rounded bg-zinc-800/80 flex items-center justify-center shrink-0">
                        <Disc3 className="w-4 h-4 text-zinc-500" />
                      </div>
                    )}
                    <div className="min-w-0">
                      <div
                        className={`text-sm font-medium truncate ${
                          isCurrent ? 'text-emerald-400' : 'text-zinc-100'
                        }`}
                      >
                        {track.title}
                      </div>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          onOpenArtist?.(track.artist);
                        }}
                        className="text-xs text-zinc-400 hover:underline truncate block text-left"
                      >
                        {track.artist}
                      </button>
                    </div>
                  </div>
                </td>
                <td className="py-2 px-3 hidden md:table-cell">
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      onOpenAlbum?.(track.album, track.albumArtist ?? track.artist);
                    }}
                    className="text-sm text-zinc-400 hover:text-zinc-200 hover:underline truncate max-w-[220px] block text-left"
                  >
                    {track.album}
                  </button>
                </td>
                <td className="py-2 px-3 hidden sm:table-cell">
                  {track.codec && (
                    <span className="inline-block text-[10px] font-semibold px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-300">
                      {track.codec}
                    </span>
                  )}
                </td>
                <td className="py-2 px-3 text-center">
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      onToggleLike(track.id);
                    }}
                    aria-label={track.liked ? 'Unlike track' : 'Like track'}
                    className={`p-1 rounded transition-colors ${
                      track.liked ? 'text-emerald-400' : 'text-zinc-600 hover:text-zinc-300'
                    }`}
                  >
                    <Heart className={`w-4 h-4 ${track.liked ? 'fill-current' : ''}`} />
                  </button>
                </td>
                <td className="py-2 px-3 text-xs text-zinc-400 text-right tabular-nums">
                  {formatDuration(track.durationMs)}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
