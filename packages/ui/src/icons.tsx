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
  scene: () => (
    <>
      <rect {...STROKE} x="3" y="5" width="18" height="14" rx="2.5" />
      <path {...STROKE} d="M3 10h18M8 5v5M13 5v5" />
    </>
  ),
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
  mic: () => (
    <>
      <rect {...FILL} x="9" y="3" width="6" height="11" rx="3" />
      <path {...STROKE} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21" />
    </>
  ),
  'mic-off': () => (
    <>
      <rect {...FILL} x="9" y="3" width="6" height="11" rx="3" />
      <path {...STROKE} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M3.5 3.5l17 17" />
    </>
  ),
  record: () => <circle {...FILL} cx="12" cy="12" r="7.5" />,
  stop: () => <rect {...FILL} x="6" y="6" width="12" height="12" rx="2" />,
  broadcast: () => (
    <>
      <circle {...FILL} cx="12" cy="12" r="2.4" />
      <path {...STROKE} d="M8 8a5.7 5.7 0 0 0 0 8M16 8a5.7 5.7 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14" />
    </>
  ),
  camera: () => (
    <>
      <rect {...STROKE} x="3" y="6.5" width="12.5" height="11" rx="2.5" />
      <path {...FILL} d="M17.5 10.5l3.7-2.2a.6.6 0 0 1 .9.5v6.4a.6.6 0 0 1-.9.5l-3.7-2.2Z" />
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
