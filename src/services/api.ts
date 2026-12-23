import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import type {
  AlbumSummary,
  AppPreferences,
  ArtistSummary,
  AudioDeviceInfo,
  EqConfig,
  HybridRecommendationsResult,
  ListeningStats,
  LyricsResult,
  PlaybackStateSnapshot,
  Playlist,
  ProviderCapability,
  RecommendationMix,
  RemoteArtistResult,
  RemotePlaylistResult,
  RemoteTrackResult,
  RepeatMode,
  ScanSummary,
  SourceKind,
  Track,
  UnifiedSearchResults,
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
  searchUnified: (query: string, includeAudius = true, includeIa = true) =>
    invoke<UnifiedSearchResults>('search_unified', { query, includeAudius, includeIa }),
  listSearchHistory: () => invoke<string[]>('list_search_history'),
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
  toggleShuffle: () => invoke<boolLike>('toggle_shuffle') as Promise<boolean>,
  cycleRepeat: () => invoke<RepeatMode>('cycle_repeat'),
  getPlaybackState: () => invoke<PlaybackStateSnapshot>('get_playback_state'),
  listAudioDevices: () => invoke<AudioDeviceInfo[]>('list_audio_devices'),
  setAudioDevice: (deviceName: string | null) =>
    invoke<void>('set_audio_device', { deviceName }),

  setDspConfig: (config: EqConfig) => invoke<void>('set_dsp_config', { config }),
  getEqPresetBands: (preset: string) => invoke<number[]>('get_eq_preset_bands', { preset }),

  searchAudius: (query: string, limit = 20) =>
    invoke<RemoteTrackResult[]>('search_audius_tracks', { query, limit }),
  getAudiusTrending: (genre?: string, limit = 24, offset = 0) =>
    invoke<RemoteTrackResult[]>('get_audius_trending', {
      genre: genre ?? null,
      limit,
      offset,
    }),
  getAudiusArtistTracks: (userId: string) =>
    invoke<[RemoteArtistResult | null, RemoteTrackResult[]]>('get_audius_artist_tracks', {
      userId,
    }),
  searchAudiusPlaylists: (query: string) =>
    invoke<RemotePlaylistResult[]>('search_audius_playlists', { query }),
  resolveRemoteStreamUrl: (sourceKind: SourceKind, externalId: string) =>
    invoke<string>('resolve_remote_stream_url', { sourceKind, externalId }),
  persistRemoteTrack: (track: RemoteTrackResult) =>
    invoke<Track>('persist_remote_track', { track }),

  getRecommendations: () => invoke<RecommendationMix[]>('get_recommendations'),
  getLyrics: (title: string, artist: string, album?: string, durationSecs?: number) =>
    invoke<LyricsResult>('get_lyrics', {
      title,
      artist,
      album: album ?? null,
      durationSecs: durationSecs ?? null,
    }),
  lookupCoverArt: (title: string, artist: string) =>
    invoke<string | null>('lookup_cover_art', { title, artist }),

  getPreferences: () => invoke<AppPreferences>('get_preferences'),
  setPreferences: (prefs: AppPreferences) => invoke<void>('set_preferences', { prefs }),

  getRegionalRadio: (language: string) =>
    invoke<RemoteTrackResult[]>('get_regional_radio', { language }),
  getListeningStats: () => invoke<ListeningStats>('get_listening_stats'),
  listRecentlyAdded: (limit = 30) => invoke<Track[]>('list_recently_added', { limit }),
  pruneMissingFiles: () => invoke<number>('prune_missing_files'),
  exportPlaylistM3u8: (playlistId: number) =>
    invoke<string>('export_playlist_m3u8', { playlistId }),
  getProviderCapabilities: () => invoke<ProviderCapability[]>('get_provider_capabilities'),
  getHybridRecommendations: () =>
    invoke<HybridRecommendationsResult>('get_hybrid_recommendations'),
  submitListenBrainzScrobble: (artist: string, track: string, album?: string | null) =>
    invoke<boolean>('submit_listenbrainz_scrobble', {
      artist,
      track,
      album: album ?? null,
    }),
  windowMinimize: () => invoke<void>('app_window_minimize'),
  windowToggleMaximize: () => invoke<boolean>('app_window_toggle_maximize'),
  windowClose: () => invoke<void>('app_window_close'),
  windowSetAlwaysOnTop: (alwaysOnTop: boolean) =>
    invoke<void>('app_window_set_always_on_top', { alwaysOnTop }),
};

type boolLike = boolean;
