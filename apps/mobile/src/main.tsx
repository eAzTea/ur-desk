import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import '@ur-desk/ui/fonts.css';
import '@ur-desk/ui/tokens.css';
import './styles.css';
import { App } from './App';
import { DeckConnection } from './connection';

const connection = new DeckConnection();

// Make the page feel like a device: no zoom gestures, no pull-to-refresh, no context menu.
const block = (e: Event) => e.preventDefault();
for (const type of ['gesturestart', 'gesturechange', 'gestureend', 'contextmenu', 'dblclick'] as const) {
  document.addEventListener(type, block);
}
document.addEventListener(
  'touchmove',
  (e) => {
    const target = e.target as HTMLElement | null;
    if (!target?.closest('input, textarea')) e.preventDefault();
  },
  { passive: false },
);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App connection={connection} />
  </StrictMode>,
);

connection.start();
