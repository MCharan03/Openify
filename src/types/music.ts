export type SourceKind =
  | 'local'
  | 'audius'
  | 'jamendo'
  | 'soundcloud'
  | 'opensubsonic'
  | 'jellyfin'
  | 'internet_archive'
  | 'wikimedia_commons'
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
  availability?: string | null;
  isExactRecording?: boolean;
  playbackKind?: string | null;
  rightsBasis?: string | null;
  provenanceUrl?: string | null;
}

export interface ProviderCapability {
  provider: string;
  displayName: string;
  fullTrackPlayback: boolean;
  previewOnly: boolean;
  liveRadio: boolean;
  authRequired: boolean;
  subscriptionRequired: boolean;
  audioQuality: string;
  nativeDspCompatible: boolean;
  restrictions: string;
  enabled: boolean;
}

export interface HybridRecommendationItem {
  id: string;
  title: string;
  artist: string;
  album: string | null;
  mbid: string | null;
  availability: 'playable_local' | 'playable_remote' | 'unavailable';
  sourceLabel: string;
  reason: string;
  localTrack: Track | null;
  remoteTrack: RemoteTrackResult | null;
}

export interface HybridMix {
  id: string;
  title: string;
  subtitle: string;
  reason: string;
  source: string;
  items: HybridRecommendationItem[];
}

export interface RecommendedArtist {
  name: string;
  mbid: string | null;
  reason: string;
  localTrackCount: number;
  artworkPath: string | null;
}

export interface HybridRecommendationsResult {
  mixes: HybridMix[];
  recommendedArtists: RecommendedArtist[];
  cloudEnabled: boolean;
  cloudStatus: string;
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
  theme: 'soft-light-glass' | 'light' | 'dark' | 'amoled';
  closeToTray: boolean;
  destroyWebviewOnTray: boolean;
  autostartWindows: boolean;
  lyricOffsetMs: number;
  glassIntensity: number;
  glassProfile: 'full' | 'balanced' | 'eco';
  dynamicColors: boolean;
  transparency: number;
  animationIntensity: 'full' | 'normal' | 'reduced' | 'off';
  batterySaver: boolean;
  lowPerformanceMode: boolean;
  listenbrainzEnabled: boolean;
  listenbrainzToken: string | null;
  listenbrainzUsername: string | null;
  jamendoClientId: string | null;
  soundcloudClientId: string | null;
  opensubsonicUrl: string | null;
  opensubsonicUser: string | null;
  opensubsonicToken: string | null;
  opensubsonicSalt: string | null;
  jellyfinUrl: string | null;
  jellyfinApiKey: string | null;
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
