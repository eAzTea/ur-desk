import { useSyncExternalStore } from 'react';
import { useT } from '@ur-desk/ui';
import type { DeckConnection } from './connection';
import { Deck } from './Deck';
import { HomeScreenGuide } from './HomeScreenGuide';
import { i18n } from './i18n';
import { PairScreen } from './PairScreen';

export function App({ connection }: { connection: DeckConnection }) {
  const snap = useSyncExternalStore(connection.subscribe, connection.getSnapshot);
  const t = useT(i18n);

  if (snap.phase === 'starting') return <main className="screen" />;

  if (snap.phase === 'unpaired' || snap.phase === 'pairing') {
    return <PairScreen connection={connection} snap={snap} />;
  }

  if (!snap.profile) {
    return (
      <main className="screen center" data-testid="connecting">
        <div className="spinner" aria-hidden="true" />
        <p className="dim">{t('conn.connecting')}</p>
      </main>
    );
  }

  const online = snap.phase === 'online';
  return (
    <>
      <Deck connection={connection} snap={snap} />
      {snap.guide && <HomeScreenGuide onClose={() => connection.dismissGuide()} />}
      {!online && (
        <div className="overlay" role="alert" data-testid="offline-overlay">
          <div className="spinner" aria-hidden="true" />
          <h2>{t('conn.offlineTitle')}</h2>
          <p className="dim">{t('conn.offlineText')}</p>
        </div>
      )}
    </>
  );
}
