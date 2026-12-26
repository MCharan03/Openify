import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Disc3 } from 'lucide-react';
import { isTauriRuntime } from '../services/api';

const MAX_ARTWORK_CACHE = 60;
const artworkCache = new Map<string, string>();

interface ArtworkImgProps {
  src: string | null;
  alt: string;
  className?: string;
  iconClassName?: string;
}

export function ArtworkImg({
  src,
  alt,
  className = 'w-10 h-10 rounded object-cover',
  iconClassName = 'w-5 h-5 opacity-55',
}: ArtworkImgProps) {
  const [failed, setFailed] = useState(false);
  const [resolved, setResolved] = useState<string | null>(() => {
    if (!src) return null;
    if (src.startsWith('http://') || src.startsWith('https://') || src.startsWith('data:')) return src;
    return artworkCache.get(src) ?? null;
  });

  useEffect(() => {
    setFailed(false);
    if (!src) {
      setResolved(null);
      return;
    }
    if (src.startsWith('http://') || src.startsWith('https://') || src.startsWith('data:')) {
      setResolved(src);
      return;
    }
    const cached = artworkCache.get(src);
    if (cached) {
      setResolved(cached);
      return;
    }
    if (!isTauriRuntime()) return;
    let active = true;
    invoke<string>('get_artwork_data_url', { path: src })
      .then((dataUrl) => {
        if (artworkCache.size >= MAX_ARTWORK_CACHE) {
          const oldest = artworkCache.keys().next().value;
          if (oldest !== undefined) artworkCache.delete(oldest);
        }
        artworkCache.set(src, dataUrl);
        if (active) setResolved(dataUrl);
      })
      .catch(() => {
        if (active) setResolved(null);
      });
    return () => {
      active = false;
    };
  }, [src]);

  if (!resolved || failed) {
    return (
      <div
        className={`${className} flex items-center justify-center`}
        style={{ background: 'radial-gradient(ellipse at 90% 18%, #D28B96, transparent 60%), linear-gradient(140deg,#A64C61,#421B29 66%,#1D1015)', color: '#F1DDE0' }}
      >
        <Disc3 className={iconClassName} style={{width: '44%', height: '44%', opacity: 0.86}} strokeWidth={1.2} aria-hidden />
      </div>
    );
  }

  return (
    <img
      src={resolved}
      alt={alt}
      loading="lazy"
      decoding="async"
      onError={() => setFailed(true)}
      className={`${className} object-cover`}
    />
  );
}
