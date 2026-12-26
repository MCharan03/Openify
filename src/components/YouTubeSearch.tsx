import { invoke } from '@tauri-apps/api/core';
import { useEffect, useRef, useState } from 'react';
import { musicApi } from '../services/api';
import type { Track } from '../types/music';

interface Video {
  durationMs: number;
  id: { videoId: string };
  snippet: { title: string; channelTitle: string };
}

type Match = [number, Track | null, boolean];

export function matchesVersion(video: Video, query: string) {
  const label = (video.snippet.title + ' ' + video.snippet.channelTitle).normalize('NFKC');
  if (!/\b(shorts?|clip|teaser)\b/i.test(query) && video.durationMs <= 60_000) return false;
  return [/\b(shorts?|ytshorts|reels?)\b/i, /\b(cover|covers|rendition)\b/i,
    /#(?:dance|dancing|dancecover|dancers|challenge)\b/i,
    /(?:^|[\s_#-])(?:piano|guitar|violin|flute)(?:$|[\s_#-])/i,
    /\b(fan made|fanmade|status video|edit|recreation|recreated|reprise|alternate version)\b/i,
    /\b(choreography|choreographer|choreo|dance practice|dance tutorial|dance performance|dance video|dance challenge)\b/i,
    /\b(remix|mashup|bootleg)\b/i, /\b(slowed|sped up|reverb|nightcore)\b/i,
    /\b(karaoke|instrumental)\b/i, /\b(reaction|teaser|trailer|tutorial)\b/i,
    /\b(live|concert|acoustic|unplugged)\b/i, /\b(lyrics?|lyrical)\b/i,
  ].every(rule => !rule.test(label) || rule.test(' ' + query + ' '));
}

export default function YouTubeSearch({ query, tracks, play, onVideo }: {
  onVideo: (title: string) => void;
  query: string;
  tracks: Track[];
  play: (list: Track[], index: number) => Promise<void>;
}) {
  const [videos, setVideos] = useState<Video[]>([]);
  const [selected, select] = useState('');
  const [attempt, retry] = useState(0);
  const [loading, setLoading] = useState(false);
  const [queue, enqueue] = useState<Video[]>([]);
  const [message, report] = useState('');
  const [busy, setBusy] = useState(false);
  const [matches, update] = useState<Record<string, Match>>({});
  const [editing, edit] = useState('');
  const player = useRef<HTMLIFrameElement>(null);
  const alive = useRef(false);

  function resolve(video: Video, correction?: number) {
    return invoke<Match>('resolve_recording', {
      video: video.id.videoId, title: video.snippet.title, durationMs: video.durationMs, correction,
    });
  }

  async function search() {
    setBusy(true);
    report('Searching YouTube…');
    try {
      const data = await invoke<{ items: Video[] }>('search_youtube', { query });
      if (!alive.current) return;
      const candidates = data.items.filter(v => /^[\w-]{11}$/.test(v.id?.videoId) && v.snippet?.title);
      const results = candidates.filter(v => matchesVersion(v, query));
      setVideos(results);
      report(results.length ? '' : 'No matching version found. Try the artist and song title.');
      const settled = await Promise.allSettled(results.map(async video => {
        const match = await resolve(video);
        if (alive.current) update(old => ({ ...old, [video.id.videoId]: match }));
      }));
      if (alive.current && settled.some(result => result.status === 'rejected')) {
        report('Some library matches could not be checked. You can still choose YouTube.');
      }
    } catch (error) {
      if (alive.current) report(typeof error === 'string' ? error : 'YouTube search failed. Try again.');
    } finally {
      if (alive.current) setBusy(false);
    }
  }

  useEffect(() => {
    alive.current = true;
    const timer = window.setTimeout(() => void search(), 1200);
    return () => { alive.current = false; window.clearTimeout(timer); };
  }, [query]);

  async function choose(video: Video, correction?: number, forceVideo = false) {
    const id = video.id.videoId;
    setBusy(true);
    report('');
    try {
      const match = forceVideo ? matches[id] : await resolve(video, correction);
      if (!alive.current) return;
      if (match) update(old => ({ ...old, [id]: match }));
      edit('');
      if (correction !== undefined) {
        report(correction ? 'Library match saved.' : 'Automatic matching restored.');
        return;
      }
      if (match?.[1] && !forceVideo) {
        select('');
        await play([match[1]], 0);
      } else {
        if ((await musicApi.getPlaybackState()).status === 'playing') await musicApi.pause();
        if (alive.current) {
          setLoading(true);
          select(id);
          retry(value => value + 1);
          return true;
        }
      }
    } catch (err) {
      report(String(err));
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    if (selected) player.current?.scrollIntoView({ block: 'center' });
    onVideo(videos.find(v => v.id.videoId === selected)?.snippet.title ?? '');
    return () => onVideo('');
  }, [selected, videos, onVideo, attempt]);
  if (!query) return null;
  return <section className="pw-glass-card rounded-3xl p-5 space-y-3">
    <div className="flex justify-between items-center">
      <h2 className="font-bold">YouTube</h2>
      <span className="text-sm">{videos.length} results</span>
    </div>
    {message && <p role="status">{message}</p>}
    {selected && <>
      <iframe ref={player} key={attempt} title="YouTube video player" className="w-full max-w-2xl aspect-video rounded-xl"
        onLoad={() => setLoading(false)}
        onError={() => { setLoading(false); report('Player connection failed. Retry or choose another video.'); }}
        src={'https://www.youtube.com/embed/' + selected + '?autoplay=1&playsinline=1'} allow="autoplay; encrypted-media; picture-in-picture" allowFullScreen
        referrerPolicy="strict-origin-when-cross-origin" />
      <div className="flex flex-wrap gap-4">
        {loading && <span role="status">Opening YouTube…</span>}
        <button className="pw-focus-ring" onClick={() => { select(''); enqueue([]); }}>Close player</button>
        <button className="pw-focus-ring" onClick={() => {
          report('');
          setLoading(true);
          retry(value => value + 1);
        }}>Retry player</button>
        {queue.length > 0 && <button className="pw-focus-ring" disabled={busy} onClick={() => {
          const [next, ...rest] = queue;
          void choose(next, undefined, true).then(ok => { if (ok) enqueue(rest); });
        }}>Next video · {queue[0].snippet.title}</button>}
      </div>
    </>}
    {videos.map(video => {
      const { id: { videoId }, snippet } = video;
      const match = matches[videoId];
      return <div key={videoId} className="flex flex-wrap items-center gap-2 rounded-2xl p-3 bg-white/5">
        <button disabled={busy} className="pw-focus-ring text-left flex-1 min-w-48 hover:underline"
          onClick={() => void choose(video)} aria-pressed={selected === videoId}>
          <strong className="block">{snippet.title}</strong>
          <span className="block text-sm">{snippet.channelTitle} · {match?.[1] ?
            (match[2] ? 'Your library selection' : 'Library metadata match') : 'YouTube player'}</span>
        </button>
        {(match?.[1] || !match) && <button disabled={busy} className="pw-focus-ring text-sm" onClick={() => void choose(video, undefined, true)}>Watch video</button>}
        {selected && selected !== videoId && <button disabled={busy} className="pw-focus-ring text-sm"
          onClick={() => enqueue(old => [...old, video])}>Queue video</button>}
        <button disabled={busy} className="pw-focus-ring pw-glass-pill px-3 py-2 rounded-full text-sm"
          onClick={() => edit(editing === videoId ? '' : videoId)}>Match source</button>
        {editing === videoId && <select className="w-full rounded-xl p-2 bg-[var(--pw-surface-pill)]" aria-label="Choose library recording"
          disabled={busy} value={match?.[2] ? match[1]?.id ?? '' : ''}
          onChange={event => void choose(video, Number(event.target.value))}>
          <option value="" disabled>Choose a local recording</option>
          <option value="0">Restore automatic matching</option>
          {tracks.filter(t => t.sourceKind === 'local').map(t =>
            <option key={t.id} value={t.id}>{t.artist} · {t.title} · {t.album}</option>)}
        </select>}
      </div>;
    })}
  </section>;
}
