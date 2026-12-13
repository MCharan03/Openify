import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import type {
  AlbumSummary,
  ArtistSummary,
  AudioDeviceInfo,
  PlaybackStateSnapshot,
  Playlist,
  RemoteTrackResult,
  RepeatMode,
  ScanSummary,
  Track,
} from '../types/music';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function resolveArtworkSrc(pathOrUrl: string | null): string | null {
  if (!pathOrUrl) return null;
  if (pathOrUrl.startsWith('http://') || pathOrUrl.startsWith('https://')) {
    return pathOrUrl;
  }
  return isTauriRuntime() ? convertFileSrc(pathOrUrl) : null;
}

export function formatDuration(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return '0:00';
  const totalSec = Math.floor(ms / 1000);
  const mins = Math.floor(totalSec / 60);
  const secs = totalSec % 60;
  return `${mins}:${secs.toString().padStart(2, '0')}`;
}

export const musicApi = {
  scanFolder: (folder: string) => invoke<ScanSummary>('scan_music_folder', { folder }),
  listWatchedFolders: () => invoke<string[]>('list_watched_folders'),
  listTracks: (limit = 500, offset = 0) => invoke<Track[]>('list_tracks', { limit, offset }),
  searchLocalTracks: (query: string, limit = 100) =>
    invoke<Track[]>('search_local_tracks', { query, limit }),
  listAlbums: () => invoke<AlbumSummary[]>('list_albums'),
  listArtists: () => invoke<ArtistSummary[]>('list_artists'),
  listLikedTracks: () => invoke<Track[]>('list_liked_tracks'),
  toggleLikeTrack: (trackId: number) => invoke<boolean>('toggle_like_track', { trackId }),
  listRecentlyPlayed: (limit = 50) => invoke<Track[]>('list_recently_played', { limit }),
  createPlaylist: (name: string, description?: string) =>
    invoke<Playlist>('create_playlist', { name, description: description ?? null }),
  listPlaylists: () => invoke<Playlist[]>('list_playlists'),
  listPlaylistTracks: (playlistId: number) =>
    invoke<Track[]>('list_playlist_tracks', { playlistId }),
  addTrackToPlaylist: (playlistId: number, trackId: number) =>
    invoke<void>('add_track_to_playlist', { playlistId, trackId }),
  removeTrackFromPlaylist: (playlistId: number, trackId: number) =>
    invoke<void>('remove_track_from_playlist', { playlistId, trackId }),
  deletePlaylist: (playlistId: number) => invoke<void>('delete_playlist', { playlistId }),

  playQueue: (tracks: Track[], startIndex: number) =>
    invoke<void>('play_queue', { tracks, startIndex }),
  pause: () => invoke<void>('pause_playback'),
  resume: () => invoke<void>('resume_playback'),
  stop: () => invoke<void>('stop_playback'),
  seek: (positionMs: number) => invoke<void>('seek_playback', { positionMs }),
  next: () => invoke<Track | null>('next_track'),
  previous: () => invoke<Track | null>('previous_track'),
  setVolume: (volume: number) => invoke<void>('set_volume', { volume }),
  setMuted: (muted: boolean) => invoke<void>('set_muted', { muted }),
  toggleShuffle: () => invoke<boolean>('toggle_shuffle'),
  cycleRepeat: () => invoke<RepeatMode>('cycle_repeat'),
  getPlaybackState: () => invoke<PlaybackStateSnapshot>('get_playback_state'),
  listAudioDevices: () => invoke<AudioDeviceInfo[]>('list_audio_devices'),
  setAudioDevice: (deviceName: string | null) =>
    invoke<void>('set_audio_device', { deviceName }),

  searchAudius: (query: string, limit = 20) =>
    invoke<RemoteTrackResult[]>('search_audius_tracks', { query, limit }),
};
