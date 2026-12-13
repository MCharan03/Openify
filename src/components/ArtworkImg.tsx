import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Disc3 } from 'lucide-react';
import { isTauriRuntime } from '../services/api';

const artworkCache = new Map<string, string>();

interface ArtworkImgProps {
  src: string | null;
  alt: string;
  className?: string;
  iconClassName?: string;
}

export function ArtworkImg({ src, alt, className = 'w-10 h-10 rounded object-cover', iconClassName = 'w-5 h-5 text-zinc-600' }: ArtworkImgProps) {
  const [resolved, setResolved] = useState<string | null>(() => {
    if (!src) return null;
    if (src.startsWith('http://') || src.startsWith('https://') || src.startsWith('data:')) return src;
    return artworkCache.get(src) ?? null;
  });

  useEffect(() => {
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

  if (!resolved) {
    return (
      <div className={`${className} bg-zinc-800/80 flex items-center justify-center shrink-0`}>
        <Disc3 className={iconClassName} />
      </div>
    );
  }

  return <img src={resolved} alt={alt} className={className} />;
}
