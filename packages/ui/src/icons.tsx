import type { ReactElement, SVGProps } from 'react';

/**
 * Built-in icon library. Names are stored in the config and must match `ICON_NAMES` in
 * crates/deck-protocol/src/model.rs and the desktop editor (apps/desktop/ui/editor.js).
 * Unknown names fall back to a plain rounded square.
 */
const FILL = { fill: 'currentColor' } as const;
const STROKE = {
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 2,
  strokeLinecap: 'round',
  strokeLinejoin: 'round',
} as const;

const SPEAKER = 'M4 9.5v5h3.5l4.5 4v-13l-4.5 4Z';

const ICONS: Record<string, () => ReactElement> = {
  'play-pause': () => (
    <>
      <path {...FILL} d="M3 5.5v13a.8.8 0 0 0 1.2.7l9-6.5a.8.8 0 0 0 0-1.3l-9-6.5A.8.8 0 0 0 3 5.5Z" />
      <rect {...FILL} x="16" y="5" width="2.2" height="14" rx="1" />
      <rect {...FILL} x="20" y="5" width="2.2" height="14" rx="1" />
    </>
  ),
  play: () => <path {...FILL} d="M7 4.6v14.8a.8.8 0 0 0 1.2.7l12-7.4a.8.8 0 0 0 0-1.4L8.2 3.9A.8.8 0 0 0 7 4.6Z" />,
  pause: () => (
    <>
      <rect {...FILL} x="6" y="4.5" width="4" height="15" rx="1.2" />
      <rect {...FILL} x="14" y="4.5" width="4" height="15" rx="1.2" />
    </>
  ),
  next: () => (
    <>
      <path {...FILL} d="M5 5.4v13.2a.8.8 0 0 0 1.2.7l9.4-6.6a.8.8 0 0 0 0-1.4L6.2 4.7A.8.8 0 0 0 5 5.4Z" />
      <rect {...FILL} x="17" y="5" width="2.6" height="14" rx="1.1" />
    </>
  ),
  previous: () => (
    <>
      <path {...FILL} d="M19 5.4v13.2a.8.8 0 0 1-1.2.7l-9.4-6.6a.8.8 0 0 1 0-1.4l9.4-6.6A.8.8 0 0 1 19 5.4Z" />
      <rect {...FILL} x="4.4" y="5" width="2.6" height="14" rx="1.1" />
    </>
  ),
  'volume-up': () => (
    <>
      <path {...FILL} d={SPEAKER} />
      <path {...STROKE} d="M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11" />
    </>
  ),
  'volume-down': () => (
    <>
      <path {...FILL} d={SPEAKER} />
      <path {...STROKE} d="M15.5 9a4.5 4.5 0 0 1 0 6" />
    </>
  ),
  mute: () => (
    <>
      <path {...FILL} d={SPEAKER} />
      <path {...STROKE} d="M16 9.5l5 5M21 9.5l-5 5" />
    </>
  ),
  star: () => <path {...FILL} d="M12 3.2l2.7 5.6 6.1.8-4.5 4.2 1.1 6-5.4-3-5.4 3 1.1-6L3.2 9.6l6.1-.8Z" />,
  folder: () => <path {...STROKE} d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />,
  back: () => <path {...STROKE} d="M10 6l-6 6 6 6M4 12h16" />,
  app: () => (
    <>
      <rect {...STROKE} x="3" y="4" width="18" height="16" rx="2.5" />
      <path {...STROKE} d="M3 9h18" />
    </>
  ),
  globe: () => (
    <>
      <circle {...STROKE} cx="12" cy="12" r="9" />
      <path {...STROKE} d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
    </>
  ),
  keyboard: () => (
    <>
      <rect {...STROKE} x="2.5" y="6" width="19" height="12" rx="2.5" />
      <path {...STROKE} d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M7 14.5h10" />
    </>
  ),
  lock: () => (
    <>
      <rect {...STROKE} x="5" y="11" width="14" height="9" rx="2" />
      <path {...STROKE} d="M8 11V8a4 4 0 0 1 8 0v3" />
    </>
  ),
  terminal: () => <path {...STROKE} d="M5 7l5 5-5 5M12 18h7" />,
  music: () => (
    <>
      <path {...STROKE} d="M9 18V6l11-2v12" />
      <circle {...STROKE} cx="6" cy="18" r="3" />
      <circle {...STROKE} cx="17" cy="16" r="3" />
    </>
  ),
  record: () => (
    <>
      <circle {...FILL} cx="12" cy="12" r="5.5" />
      <circle {...STROKE} cx="12" cy="12" r="9" />
    </>
  ),
  scene: () => (
    <>
      <rect {...STROKE} x="3" y="6" width="13" height="12" rx="2.5" />
      <path {...STROKE} d="M16 10.5l5-3v9l-5-3" />
    </>
  ),
  stream: () => (
    <>
      <circle {...FILL} cx="12" cy="12" r="2" />
      <path {...STROKE} d="M7.5 7.5a6.5 6.5 0 0 0 0 9M16.5 7.5a6.5 6.5 0 0 1 0 9M4.5 4.5a10.5 10.5 0 0 0 0 15M19.5 4.5a10.5 10.5 0 0 1 0 15" />
    </>
  ),
  mic: () => (
    <>
      <rect {...STROKE} x="9" y="3" width="6" height="11" rx="3" />
      <path {...STROKE} d="M5 11a7 7 0 0 0 14 0M12 18v3" />
    </>
  ),
  bolt: () => <path {...STROKE} d="M13 3L5 14h6l-1 7 8-11h-6Z" />,
  stop: () => <rect {...FILL} x="6" y="6" width="12" height="12" rx="2" />,
  file: () => <path {...STROKE} d="M6 3h8l5 5v13H6ZM14 3v5h5" />,
  close: () => <path {...STROKE} d="M6 6l12 12M18 6L6 18" />,
  camera: () => <path {...STROKE} d="M4 8h3l1.5-2h7L17 8h3v11H4zM12 11.5a3 3 0 100 6 3 3 0 000-6z" />,
  chat: () => <path {...STROKE} d="M4 5h16v11H9l-5 4z" />,
  clip: () => <path {...STROKE} d="M6 6a2.5 2.5 0 110 5 2.5 2.5 0 010-5zM6 13a2.5 2.5 0 110 5 2.5 2.5 0 010-5zM8 9.5L20 17M8 14.5L20 7" />,
  power: () => <path {...STROKE} d="M12 3v8M7 6.5a7 7 0 1010 0" />,
  monitor: () => <path {...STROKE} d="M3 5h18v11H3zM9 20h6M12 16v4" />,
  text: () => <path {...STROKE} d="M5 6h14M12 6v13M9 19h6" />,
  eye: () => (
    <>
      <path {...STROKE} d="M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12Z" />
      <circle {...FILL} cx="12" cy="12" r="2.8" />
    </>
  ),
  'eye-off': () => (
    <path
      {...STROKE}
      d="M2 12s3.6-6.5 10-6.5c2 0 3.7.6 5.1 1.4M22 12s-3.6 6.5-10 6.5c-2 0-3.7-.6-5.1-1.4M4 4l16 16"
    />
  ),
  'mic-off': () => (
    <>
      <rect {...FILL} x="9" y="3" width="6" height="11" rx="3" />
      <path {...STROKE} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M3.5 3.5l17 17" />
    </>
  ),
  broadcast: () => (
    <>
      <circle {...FILL} cx="12" cy="12" r="2.4" />
      <path {...STROKE} d="M8 8a5.7 5.7 0 0 0 0 8M16 8a5.7 5.7 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14" />
    </>
  ),
  replay: () => (
    <>
      <path {...STROKE} d="M4 12a8 8 0 1 0 2.6-5.9M4 4v4.5h4.5" />
      <path {...FILL} d="M10.5 9v6l4.5-3Z" />
    </>
  ),
};

export function iconNames(): string[] {
  return Object.keys(ICONS);
}

export function DeckIcon({
  name,
  size = 28,
  ...rest
}: { name?: string | undefined; size?: number } & Omit<SVGProps<SVGSVGElement>, 'name'>) {
  const draw = name ? ICONS[name] : undefined;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" {...rest}>
      {draw ? draw() : <rect {...FILL} x="5" y="5" width="14" height="14" rx="3" />}
    </svg>
  );
}
