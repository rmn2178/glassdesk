import { useEffect, useRef, useState } from "react";
import { Card } from "./controls";
import {
  type WallpaperApplyState,
  applyWallpaper,
  getWallpaperApplyState,
  loadWallpaperSelection,
  subscribeWallpaperApply,
} from "./config";
import { WALLPAPERS } from "./wallpaper-catalog";

interface WallpaperTexts {
  wallpaperGalleryTitle: string;
  wallpaperGalleryHint: string;
  wallpaperApplyLabel: string;
  wallpaperApplying: string;
  wallpaperApplyError: string;
  wallpaperNames: readonly string[];
}

/** Mounted only in Appearance. No polling, full-size image decoding or remote URLs. */
export function WallpaperGallery({ texts, onApplied }: { texts: WallpaperTexts; onApplied: (preview: string) => void }) {
  const initialApply = getWallpaperApplyState();
  const [selected, setSelected] = useState<number | null>(initialApply.lastAppliedId);
  const [pending, setPending] = useState<number | null>(initialApply.pendingId);
  const [failed, setFailed] = useState(initialApply.failed);
  const revision = useRef(0);
  const seenApplyVersion = useRef(initialApply.version);

  useEffect(() => {
    let alive = true;
    const sync = (state: WallpaperApplyState) => {
      if (!alive) return;
      seenApplyVersion.current = state.version;
      setPending(state.pendingId);
      setFailed(state.failed);
      if (state.pendingId === null && !state.failed && state.lastAppliedId !== null) {
        revision.current += 1;
        setSelected(state.lastAppliedId);
      }
    };
    const unsubscribe = subscribeWallpaperApply(sync);
    const latest = getWallpaperApplyState();
    if (latest.version !== seenApplyVersion.current) {
      sync(latest);
    }
    const current = revision.current;
    loadWallpaperSelection().then((id) => {
      if (alive && revision.current === current) setSelected(id);
    }).catch(() => { /* An unavailable read must not prevent an explicit choice. */ });
    return () => {
      alive = false;
      unsubscribe();
    };
  }, []);

  const choose = async (id: number, preview: string) => {
    // Module-level pending state closes the gap before React paints and survives tab switches.
    if (getWallpaperApplyState().pendingId !== null) return;
    revision.current += 1;
    try {
      await applyWallpaper(id, preview);
      // Keep other Settings previews current even if the user has navigated away.
      onApplied(preview);
    } catch {
      // Failure state is published to any mounted gallery via subscribeWallpaperApply.
    }
  };

  return <Card title={texts.wallpaperGalleryTitle}>
    <p className="wallpaper-hint">{texts.wallpaperGalleryHint}</p>
    <div className="wallpaper-grid">
      {WALLPAPERS.map(({ id, preview, width, height }) => {
        const name = texts.wallpaperNames[id - 1];
        return <button type="button" className="wallpaper-choice" key={id}
          data-wallpaper-id={id} title={name}
          aria-label={texts.wallpaperApplyLabel.replace("{name}", name)}
          aria-pressed={selected === id} aria-busy={pending === id || undefined}
          disabled={pending !== null} onClick={() => choose(id, preview)}>
          <span className="wallpaper-image">
            <img src={preview} width={width} height={height} loading="lazy" decoding="async" alt="" />
            {pending === id ? <span className="wallpaper-pending" aria-hidden="true" /> : null}
            {selected === id ? <span className="wallpaper-check" aria-hidden="true">
              <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2"><path d="m4 8 2.5 2.5L12 5" /></svg>
            </span> : null}
            <span className="wallpaper-name" aria-hidden="true">{name}</span>
          </span>
        </button>;
      })}
    </div>
    {pending !== null || failed ? <p className="wallpaper-status" role={failed ? "alert" : "status"}>
      {failed ? texts.wallpaperApplyError : texts.wallpaperApplying}
    </p> : null}
  </Card>;
}
