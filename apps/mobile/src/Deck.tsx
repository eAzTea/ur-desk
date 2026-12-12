import { useRef, useState } from 'react';
import { DeckIcon, useT } from '@ur-desk/ui';
import type { PublicElement } from '@ur-desk/protocol';
import type { DeckConnection, Snapshot } from './connection';
import { i18n } from './i18n';

const LONG_PRESS_MS = 500;
const MOVE_TOLERANCE_PX = 18;

export function Deck({ connection, snap }: { connection: DeckConnection; snap: Snapshot }) {
  const t = useT(i18n);
  const profile = snap.profile;
  const folder = profile?.folders.find((f) => f.id === profile.rootFolder);
  const page = folder?.pages[0];

  if (!page || page.elements.length === 0) {
    return (
      <main className="screen center">
        <p className="dim">{t('deck.empty')}</p>
      </main>
    );
  }

  return (
    <main className="deck" data-testid="deck">
      <div
        className="grid"
        style={{ gridTemplateColumns: `repeat(${page.cols}, minmax(0, 1fr))`, gridTemplateRows: `repeat(${page.rows}, minmax(0, 1fr))` }}
      >
        {page.elements.map((el) => (
          <Tile key={el.id} el={el} connection={connection} feedback={snap.feedback[el.id]} />
        ))}
      </div>
    </main>
  );
}

function Tile({
  el,
  connection,
  feedback,
}: {
  el: PublicElement;
  connection: DeckConnection;
  feedback: Snapshot['feedback'][string] | undefined;
}) {
  const t = useT(i18n);
  const [pressed, setPressed] = useState(false);
  const gesture = useRef<{ id: number; long: boolean; cancelled: boolean; timer: number; x: number; y: number } | null>(null);

  const down = (e: React.PointerEvent<HTMLButtonElement>) => {
    if (gesture.current) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    setPressed(true);
    navigator.vibrate?.(8);
    const g = { id: e.pointerId, long: false, cancelled: false, timer: 0, x: e.clientX, y: e.clientY };
    if (el.on.longPress) {
      g.timer = window.setTimeout(() => {
        g.long = true;
        navigator.vibrate?.(20);
        connection.press(el.id, 'longPress');
      }, LONG_PRESS_MS);
    }
    gesture.current = g;
    if (el.on.down) connection.press(el.id, 'down');
  };

  const move = (e: React.PointerEvent<HTMLButtonElement>) => {
    const g = gesture.current;
    if (!g || g.cancelled || g.id !== e.pointerId) return;
    if (Math.hypot(e.clientX - g.x, e.clientY - g.y) > MOVE_TOLERANCE_PX) {
      g.cancelled = true;
      window.clearTimeout(g.timer);
      setPressed(false);
    }
  };

  const end = (e: React.PointerEvent<HTMLButtonElement>, cancelled: boolean) => {
    const g = gesture.current;
    if (!g || g.id !== e.pointerId) return;
    gesture.current = null;
    window.clearTimeout(g.timer);
    setPressed(false);
    if (el.on.up) connection.press(el.id, 'up');
    if (!cancelled && !g.cancelled && !g.long && el.on.tap) connection.press(el.id, 'tap');
  };

  const state = feedback?.state;
  const errorText = state === 'error' ? t(`err.${feedback?.code ?? 'generic'}`) : null;
  const cls = ['tile', pressed ? 'pressed' : '', state ? `is-${state}` : ''].join(' ').trim();

  return (
    <button
      type="button"
      className={cls}
      data-testid={`tile-${el.id}`}
      data-state={state ?? 'idle'}
      style={{
        gridColumn: `${el.col + 1} / span ${el.colSpan}`,
        gridRow: `${el.row + 1} / span ${el.rowSpan}`,
        ...(el.appearance.color ? ({ '--tile': el.appearance.color } as React.CSSProperties) : null),
      }}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={(e) => end(e, false)}
      onPointerCancel={(e) => end(e, true)}
      onContextMenu={(e) => e.preventDefault()}
    >
      <DeckIcon name={el.appearance.icon} size={34} />
      {el.appearance.title && <span className="tile-title">{el.appearance.title}</span>}
      {errorText && (
        <span className="tile-error" role="status">
          {errorText}
        </span>
      )}
    </button>
  );
}
