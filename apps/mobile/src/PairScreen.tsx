import { useState } from 'react';
import { useT } from '@ur-desk/ui';
import type { DeckConnection, Snapshot } from './connection';
import { i18n } from './i18n';

export function PairScreen({ connection, snap }: { connection: DeckConnection; snap: Snapshot }) {
  const t = useT(i18n);
  const [code, setCode] = useState('');

  if (snap.phase === 'pairing') {
    return (
      <main className="screen center" data-testid="pair-wait">
        <h1>{t('pair.waitTitle')}</h1>
        {snap.verify ? (
          <>
            <div className="verify" data-testid="verify">
              {snap.verify}
            </div>
            <p className="dim">{t('pair.waitText')}</p>
          </>
        ) : (
          <>
            <div className="spinner" aria-hidden="true" />
            <p className="dim">{t('pair.waitStarting')}</p>
          </>
        )}
      </main>
    );
  }

  const error = snap.revoked ? 'revoked' : snap.pairError;
  const needsCode = !snap.hasInvite;
  const canSubmit = snap.deviceName.trim().length > 0 && (!needsCode || /^\d{6}$/.test(code));

  return (
    <main className="screen center">
      <form
        className="card"
        onSubmit={(e) => {
          e.preventDefault();
          if (canSubmit) connection.pair(needsCode ? code : undefined);
        }}
      >
        <img className="logo" src="/logo.svg" alt="" draggable={false} />
        <h1>{t('pair.title')}</h1>
        <p className="dim">{t(needsCode ? 'pair.codeText' : 'pair.inviteText')}</p>
        {error && (
          <p className="error" role="alert" data-testid="pair-error">
            {t(`pair.err.${error}`)}
          </p>
        )}
        <label>
          <span>{t('pair.nameLabel')}</span>
          <input
            data-testid="device-name"
            value={snap.deviceName}
            maxLength={40}
            autoComplete="off"
            onChange={(e) => connection.setDeviceName(e.target.value)}
          />
        </label>
        {needsCode && (
          <label>
            <span>{t('pair.codeLabel')}</span>
            <input
              data-testid="pair-code"
              value={code}
              inputMode="numeric"
              pattern="[0-9]*"
              maxLength={6}
              autoComplete="one-time-code"
              placeholder="000000"
              onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))}
            />
          </label>
        )}
        <button className="primary" type="submit" disabled={!canSubmit} data-testid="pair-submit">
          {t('pair.button')}
        </button>
        {snap.hasInvite && snap.hasSavedDevice && (
          <button className="ghost" type="button" onClick={() => connection.cancelInvite()}>
            {t('pair.cancel')}
          </button>
        )}
      </form>
    </main>
  );
}
