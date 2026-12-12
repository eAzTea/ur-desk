import { useT } from '@ur-desk/ui';
import { detectPlatform, type Platform } from './connection';
import { i18n } from './i18n';

const STEPS: Record<Exclude<Platform, 'other'>, string[]> = {
  ios: ['guide.ios.1', 'guide.ios.2', 'guide.ios.3', 'guide.ios.4'],
  android: ['guide.android.1', 'guide.android.2', 'guide.android.3'],
};

export function HomeScreenGuide({ onClose }: { onClose: () => void }) {
  const t = useT(i18n);
  const platform = detectPlatform(navigator.userAgent, navigator.maxTouchPoints);
  const platforms: Exclude<Platform, 'other'>[] = platform === 'other' ? ['ios', 'android'] : [platform];

  return (
    <div className="overlay guide" role="dialog" aria-modal="true" aria-labelledby="guide-title" data-testid="guide">
      <div className="card guide-card">
        <img className="logo" src="/logo.svg" alt="" draggable={false} />
        <h2 id="guide-title">{t('guide.title')}</h2>
        <p className="dim">{t('guide.intro')}</p>
        {platforms.map((p) => (
          <section key={p} data-testid={`guide-${p}`}>
            <h3>{t(`guide.${p}.title`)}</h3>
            <ol>
              {STEPS[p].map((key) => (
                <li key={key}>{t(key)}</li>
              ))}
            </ol>
          </section>
        ))}
        <p className="dim small">{t('guide.note')}</p>
        <button className="primary" type="button" onClick={onClose} data-testid="guide-close">
          {t('guide.close')}
        </button>
      </div>
    </div>
  );
}
