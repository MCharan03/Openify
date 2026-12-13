export type SourceKind =
  | 'local'
  | 'audius'
  | 'opensubsonic'
  | 'jellyfin'
  | 'internet_archive'
  | 'radio_browser';

export type RepeatMode = 'off' | 'all' | 'one';

export type PlaybackStatus = 'stopped' | 'playing' | 'paused';

export interface EqConfig {
  enabled: boolean;
  preset: string;
  preampDb: number;
  bassBoostDb: number;
  bandsDb: number[];
  normalizeVolume: boolean;
  playbackSpeed: number;
  crossfadeMs: number;
  balance: number;
  mono: boolean;
}

export interface Track {
  id: number;
  sourceKind: string;
  externalId: string | null;
  filePath: string;
  fileHash: string | null;
  title: string;
  artist: string;
  album: string;
  albumArtist: string | null;
  genre: string | null;
  year: number | null;
  trackNumber: number | null;
  discNumber: number | null;
  durationMs: number;
  sampleRate: number | null;
  bitrate: number | null;
  codec: string | null;
  artworkPath: string | null;
  liked: boolean;
  playCount: number;
  addedAt: number;
  modifiedAt: number;
}

export interface AlbumSummary {
  album: string;
  artist: string;
  year: number | null;
  trackCount: number;
  durationMs: number;
  artworkPath: string | null;
}

export interface ArtistSummary {
  artist: string;
  albumCount: number;
  trackCount: number;
  artworkPath: string | null;
}

export interface Playlist {
  id: number;
  name: string;
  description: string | null;
  trackCount: number;
  createdAt: number;
}

export interface PlaybackStateSnapshot {
  status: PlaybackStatus;
  currentTrack: Track | null;
  positionMs: number;
  durationMs: number;
  volume: number;
  muted: boolean;
  buffering: boolean;
  bufferedBytes: number;
  shuffle: boolean;
  repeat: RepeatMode;
  queue: Track[];
  queueIndex: number | null;
  activeDevice: string | null;
  lastError: string | null;
  spectrum: number[];
  dsp: EqConfig;
}

export interface AudioDeviceInfo {
  name: string;
  isDefault: boolean;
}

export interface ScanSummary {
  folder: string;
  scannedFiles: number;
  added: number;
  updated: number;
  skippedDuplicates: number;
  errors: number;
}

export interface RemoteTrackResult {
  sourceKind: SourceKind;
  externalId: string;
  title: string;
  artist: string;
  album: string | null;
  durationMs: number;
  artworkUrl: string | null;
  streamUrl: string;
  genre: string | null;
  isStreamable: boolean;
}

export interface RemoteArtistResult {
  sourceKind: SourceKind;
  externalId: string;
  name: string;
  handle: string | null;
  followerCount: number;
  trackCount: number;
  bio: string | null;
  avatarUrl: string | null;
}

export interface RemotePlaylistResult {
  sourceKind: SourceKind;
  externalId: string;
  name: string;
  creator: string;
  trackCount: number;
  artworkUrl: string | null;
}

export interface ProviderStatus {
  provider: SourceKind;
  available: boolean;
  message: string;
}

export interface UnifiedSearchResults {
  query: string;
  localTracks: Track[];
  remoteTracks: RemoteTrackResult[];
  remoteArtists: RemoteArtistResult[];
  remotePlaylists: RemotePlaylistResult[];
  providerStatuses: ProviderStatus[];
}

export interface RecommendationMix {
  id: string;
  title: string;
  subtitle: string;
  reason: string;
  tracks: Track[];
}

export interface LyricLine {
  timeMs: number;
  text: string;
}

export interface LyricsResult {
  trackTitle: string;
  artistName: string;
  syncedLines: LyricLine[];
  plainText: string | null;
  provider: string;
}

export interface AppPreferences {
  theme: 'dark' | 'light' | 'amoled';
  closeToTray: boolean;
  destroyWebviewOnTray: boolean;
  autostartWindows: boolean;
  lyricOffsetMs: number;
}

export interface ListeningStats {
  totalPlays: number;
  totalListeningMs: number;
  likedCount: number;
  libraryTracks: number;
  topArtists: [string, number][];
  topGenres: [string, number][];
  topTracks: Track[];
}
