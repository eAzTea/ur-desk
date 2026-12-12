import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createInterface } from 'node:readline';
import type { Page } from '@playwright/test';

export type HarnessEvent = { event: string; [k: string]: unknown };

/** Starts the real server (`deck-server --features e2e`) on loopback with a fresh data directory. */
export class Harness {
  readonly events: HarnessEvent[] = [];
  url = '';
  code = '';
  private child!: ChildProcessWithoutNullStreams;
  private dir = '';
  private waiters: Array<{ pred: (e: HarnessEvent) => boolean; resolve: (e: HarnessEvent) => void }> = [];

  static async start(opts: { seedConfig?: string; port?: number } = {}): Promise<Harness> {
    const h = new Harness();
    h.dir = mkdtempSync(join(tmpdir(), 'ur-desk-e2e-'));
    if (opts.seedConfig && existsSync(opts.seedConfig)) copyFileSync(opts.seedConfig, join(h.dir, 'config.json'));
    const here = dirname(fileURLToPath(import.meta.url));
    const exe = resolve(here, '..', '..', 'target', 'debug', process.platform === 'win32' ? 'deck-server.exe' : 'deck-server');
    if (!existsSync(exe)) throw new Error(`Build the harness first: cargo build -p deck-server --features e2e (${exe})`);
    h.child = spawn(exe, ['--data-dir', h.dir, '--bind', '127.0.0.1', '--port', String(opts.port ?? 47_990), '--e2e'], { stdio: 'pipe' });
    createInterface({ input: h.child.stdout }).on('line', (line) => {
      try {
        const e = JSON.parse(line) as HarnessEvent;
        h.events.push(e);
        if (e.event === 'ready') h.url = String(e.url);
        if (e.event === 'pairing') h.code = String(e.code);
        h.waiters = h.waiters.filter((w) => (w.pred(e) ? (w.resolve(e), false) : true));
      } catch {
        /* not a JSON line */
      }
    });
    await h.wait((e) => e.event === 'ready', 15_000);
    await h.wait((e) => e.event === 'pairing', 5_000).catch(() => undefined);
    return h;
  }

  wait(pred: (e: HarnessEvent) => boolean, ms = 10_000): Promise<HarnessEvent> {
    const seen = this.events.find(pred);
    if (seen) return Promise.resolve(seen);
    return new Promise((res, rej) => {
      const t = setTimeout(() => rej(new Error('timed out waiting for harness event')), ms);
      this.waiters.push({ pred, resolve: (e) => (clearTimeout(t), res(e)) });
    });
  }

  send(line: string) {
    this.child.stdin.write(line + '\n');
  }

  /** Pairs a page through the real UI: code entry, then the PC-side confirmation. */
  async pair(page: Page, name = 'Test phone', { keepGuide = false } = {}) {
    await page.goto(this.url);
    await page.getByTestId('device-name').fill(name);
    await page.getByTestId('pair-code').fill(this.code);
    const before = this.events.length;
    await page.getByTestId('pair-submit').click();
    const req = await this.wait((e) => e.event === 'pairRequest' && this.events.indexOf(e) >= before);
    this.send(`confirm ${String(req.id)}`);
    await page.getByTestId('deck').waitFor();
    if (!keepGuide) await page.getByTestId('guide-close').click();
  }

  async stop() {
    this.send('quit');
    await new Promise((r) => setTimeout(r, 300));
    this.child.kill();
    rmSync(this.dir, { recursive: true, force: true });
  }
}

