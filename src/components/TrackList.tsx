import { memo } from 'react';
import { Heart, Play, Trash2 } from 'lucide-react';
import { formatDuration } from '../services/api';
import { ArtworkImg } from './ArtworkImg';
import type { Playlist, Track } from '../types/music';

interface TrackListProps {
  tracks: Track[];
  currentTrackId?: number | null;
  loading?: boolean;
  emptyMessage?: string;
  playlists?: Playlist[];
  onPlayTrack: (tracks: Track[], index: number) => void;
  onToggleLike: (trackId: number) => void;
  onAddToPlaylist?: (playlistId: number, trackId: number) => void;
  onRemoveFromPlaylist?: (trackId: number) => void;
  onOpenAlbum?: (album: string, artist: string) => void;
  onOpenArtist?: (artist: string) => void;
}

export const TrackList = memo(function TrackList({
  tracks,
  currentTrackId,
  loading,
  emptyMessage = 'No tracks found.',
  playlists,
  onPlayTrack,
  onToggleLike,
  onAddToPlaylist,
  onRemoveFromPlaylist,
  onOpenAlbum,
  onOpenArtist,
}: TrackListProps) {
  if (loading) {
    return (
      <div className="space-y-2 animate-pulse">
        {Array.from({ length: 6 }).map((_, idx) => (
          <div key={idx} className="h-12 rounded-2xl pw-glass-card" />
        ))}
      </div>
    );
  }

  if (tracks.length === 0) {
    return (
      <div
        className="pw-glass-card rounded-3xl flex flex-col items-center justify-center py-14 text-center"
      >
        <p className="text-sm font-medium" style={{ color: 'var(--pw-text-secondary)' }}>
          {emptyMessage}
        </p>
      </div>
    );
  }

  return (
    <div className="pw-recording-list w-full overflow-hidden">
      <table className="w-full table-fixed text-left border-collapse">
        <thead>
          <tr
            className="text-[11px] uppercase tracking-wider border-b whitespace-nowrap"
            style={{ color: 'var(--pw-text-muted)', borderColor: 'var(--pw-border-subtle)' }}
          >
            <th className="py-2.5 px-2 w-10">#</th>
            <th className="py-2.5 px-2">Title</th>
            <th className="py-2.5 px-2 w-44 hidden md:table-cell">Album</th>
            <th className="py-2.5 px-2 w-24 hidden 2xl:table-cell">Source</th>
            <th className="py-2.5 px-2 w-24 text-right" style={{ width: onAddToPlaylist && playlists?.length ? 232 : 134 }}>Time</th>
          </tr>
        </thead>
        <tbody className="text-sm">
          {tracks.map((track, idx) => {
            const isCurrent = track.id === currentTrackId;
            return (
              <tr
                key={track.id}
                onDoubleClick={() => onPlayTrack(tracks, idx)}
                className="group rounded-2xl transition-colors cursor-pointer"
                style={{
                  background: isCurrent ? 'var(--pw-nav-active)' : 'transparent',
                }}
              >
                <td className="py-2 px-3 text-xs tabular-nums" style={{ color: 'var(--pw-text-muted)' }}>
                  <button
                    onClick={() => onPlayTrack(tracks, idx)}
                    aria-label={`Play ${track.title}`}
                    className="pw-focus-ring w-6 h-6 rounded-full flex items-center justify-center cursor-pointer"
                    style={{ color: isCurrent ? 'var(--pw-accent)' : 'var(--pw-text-secondary)' }}
                  >
                    <span className="group-hover:hidden">{idx + 1}</span>
                    <Play className="w-3.5 h-3.5 hidden group-hover:block fill-current" />
                  </button>
                </td>
                <td className="py-2 px-3">
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="w-10 h-10 rounded-xl overflow-hidden shrink-0 shadow-xs">
                      <ArtworkImg src={track.artworkPath} alt={track.album} className="w-full h-full" />
                    </div>
                    <div className="min-w-0">
                      <div
                        className="font-semibold truncate text-[13px]"
                        style={{ color: isCurrent ? 'var(--pw-accent)' : 'var(--pw-text-primary)' }}
                      >
                        {track.title}
                      </div>
                      <button
                        onClick={() => onOpenArtist?.(track.artist)}
                        className="text-xs hover:underline truncate block cursor-pointer"
                        style={{ color: 'var(--pw-text-secondary)' }}
                      >
                        {track.artist}
                      </button>
                    </div>
                  </div>
                </td>
                <td className="py-2 px-3 hidden md:table-cell text-xs">
                  <button
                    onClick={() => onOpenAlbum?.(track.album, track.artist)}
                    className="hover:underline truncate max-w-[200px] block cursor-pointer"
                    style={{ color: 'var(--pw-text-secondary)' }}
                  >
                    {track.album}
                  </button>
                </td>
                <td className="py-2 px-2 hidden 2xl:table-cell whitespace-nowrap">
                  <span className="pw-glass-pill text-[10px] font-semibold uppercase px-2 py-0.5 rounded-full">
                    {track.sourceKind === 'local' ? (track.codec ?? 'Local') : track.sourceKind}
                  </span>
                </td>
                <td className="py-2 px-3 text-right">
                  <div className="flex items-center justify-end gap-2">
                    {onAddToPlaylist && playlists && playlists.length > 0 && (
                      <select
                        aria-label={`Add ${track.title} to playlist`}
                        defaultValue=""
                        onChange={(e) => {
                          const pid = Number(e.target.value);
                          if (pid > 0) {
                            onAddToPlaylist(pid, track.id);
                            e.target.value = '';
                          }
                        }}
                        className="pw-glass-pill pw-focus-ring rounded-full text-xs px-2 py-1 cursor-pointer w-28"
                        style={{ color: 'var(--pw-text-secondary)' }}
                      >
                        <option value="">+ Playlist</option>
                        {playlists.map((pl) => (
                          <option key={pl.id} value={pl.id}>
                            {pl.name}
                          </option>
                        ))}
                      </select>
                    )}
                    {onRemoveFromPlaylist && (
                      <button
                        onClick={() => onRemoveFromPlaylist(track.id)}
                        aria-label={`Remove ${track.title} from playlist`}
                        title="Remove from playlist"
                        className="pw-focus-ring p-1 rounded-lg hover:text-rose-600 cursor-pointer"
                        style={{ color: 'var(--pw-text-muted)' }}
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    )}
                    <button
                      onClick={() => onToggleLike(track.id)}
                      aria-label={track.liked ? `Unlike ${track.title}` : `Like ${track.title}`}
                      className="pw-focus-ring p-1 rounded-lg cursor-pointer"
                    >
                      <Heart
                        className="w-4 h-4"
                        style={{
                          color: track.liked ? '#E11D48' : 'var(--pw-text-muted)',
                          fill: track.liked ? '#E11D48' : 'none',
                        }}
                      />
                    </button>
                    <span className="text-xs tabular-nums w-10" style={{ color: 'var(--pw-text-muted)' }}>
                      {formatDuration(track.durationMs)}
                    </span>
                  </div>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
});
