import {
  PROTOCOL_VERSION,
  parseServerMsg,
  type ClientMsg,
  type InputKind,
  type PublicProfile,
} from '@ur-desk/protocol';

export type Phase = 'starting' | 'unpaired' | 'pairing' | 'connecting' | 'online' | 'offline';
export type FeedbackState = 'pending' | 'ok' | 'error';

export interface Snapshot {
  phase: Phase;
  profile: PublicProfile | null;
  deviceName: string;
  /** Number shown on both screens while the PC confirms the pairing. */
  verify: string | null;
  /** Stable code of the last pairing problem. */
  pairError: string | null;
  /** The PC forgot this device (revoked); pairing is needed again. */
  revoked: boolean;
  /** A pairing token arrived through the QR code. */
  hasInvite: boolean;
  /** A device token is stored, so "cancel pairing" has something to return to. */
  hasSavedDevice: boolean;
  /** Show the "add to home screen" guide (once, right after the first pairing). */
  guide: boolean;
  feedback: Readonly<Record<string, { state: FeedbackState; code?: string }>>;
  attempt: number;
}

const TOKEN_KEY = 'urdesk.token';
const NAME_KEY = 'urdesk.name';
const GUIDE_KEY = 'urdesk.guideSeen';
const BACKOFF_MS = [300, 600, 1200, 2500, 4000];
const CONNECT_TIMEOUT_MS = 5000;
const PING_EVERY_MS = 4000;
const PONG_TIMEOUT_MS = 8000;
const ACK_TIMEOUT_MS = 4000;

export function backoffDelay(attempt: number, random = Math.random): number {
  const base = BACKOFF_MS[Math.min(attempt, BACKOFF_MS.length - 1)] ?? 4000;
  return Math.round(base * (0.8 + random() * 0.4));
}

function storage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export type Platform = 'ios' | 'android' | 'other';

export function detectPlatform(ua: string, maxTouchPoints = 0): Platform {
  if (/iPhone|iPad|iPod/i.test(ua)) return 'ios';
  // iPadOS reports a desktop Mac user agent.
  if (/Macintosh/i.test(ua) && maxTouchPoints > 1) return 'ios';
  if (/Android/i.test(ua)) return 'android';
  return 'other';
}

/** True when the page already runs as an installed home-screen app. */
function isStandalone(): boolean {
  const nav = navigator as Navigator & { standalone?: boolean };
  return nav.standalone === true || window.matchMedia?.('(display-mode: standalone)').matches === true;
}

export function defaultDeviceName(ua: string): string {
  if (/iPad/i.test(ua)) return 'iPad';
  if (/iPhone/i.test(ua)) return 'iPhone';
  if (/Android/i.test(ua)) return /Mobile/i.test(ua) ? 'Android phone' : 'Android tablet';
  return 'Browser';
}

export class DeckConnection {
  private snap: Snapshot;
  private listeners = new Set<() => void>();
  private ws: WebSocket | null = null;
  private token: string | null = null;
  private invite: string | null = null;
  private seq = 0;
  private attempt = 0;
  private everOnline = false;
  private pending = new Map<number, { element: string; timer: number }>();
  private reconnectTimer: number | undefined;
  private connectTimer: number | undefined;
  private pingTimer: number | undefined;
  private pongDeadline: number | undefined;
  private feedbackTimers = new Map<string, number>();
  private pairingSocket = false;
  private nextPing = 0;

  constructor() {
    const store = storage();
    this.token = store?.getItem(TOKEN_KEY) ?? null;
    this.snap = {
      phase: 'starting',
      profile: null,
      deviceName: store?.getItem(NAME_KEY) ?? defaultDeviceName(navigator.userAgent),
      verify: null,
      pairError: null,
      revoked: false,
      hasInvite: false,
      hasSavedDevice: this.token !== null,
      guide: false,
      feedback: {},
      attempt: 0,
    };
  }

  subscribe = (cb: () => void): (() => void) => {
    this.listeners.add(cb);
    return () => this.listeners.delete(cb);
  };

  getSnapshot = (): Snapshot => this.snap;

  private set(patch: Partial<Snapshot>): void {
    this.snap = { ...this.snap, ...patch };
    this.listeners.forEach((l) => l());
  }

  start(): void {
    const m = /[#&]t=([0-9a-f]+)/i.exec(window.location.hash);
    if (m) {
      this.invite = m[1] ?? null;
      history.replaceState(null, '', window.location.pathname + window.location.search);
    }
    document.addEventListener('visibilitychange', this.onVisible);
    window.addEventListener('online', this.onWake);
    window.addEventListener('pageshow', this.onWake);
    if (this.invite) {
      this.set({ phase: 'unpaired', hasInvite: true });
    } else if (this.token) {
      this.connect();
    } else {
      this.set({ phase: 'unpaired' });
    }
  }

  /** Back from the pairing screen to the saved device identity. */
  cancelInvite(): void {
    this.invite = null;
    this.set({ hasInvite: false, pairError: null });
    if (this.token) this.connect();
  }

  setDeviceName(name: string): void {
    this.set({ deviceName: name });
  }

  dismissGuide(): void {
    storage()?.setItem(GUIDE_KEY, '1');
    this.set({ guide: false });
  }

  /** Pair with the QR token (if present) or a 6-digit code typed by the user. */
  pair(code?: string): void {
    const secret = this.invite ?? code?.trim();
    const name = this.snap.deviceName.trim() || defaultDeviceName(navigator.userAgent);
    if (!secret) return;
    storage()?.setItem(NAME_KEY, name);
    this.cleanupSocket();
    this.pairingSocket = true;
    this.set({ phase: 'pairing', verify: null, pairError: null, revoked: false });
    const ws = this.open();
    ws.onopen = () => {
      window.clearTimeout(this.connectTimer);
      this.sendRaw({ t: 'pairRequest', v: PROTOCOL_VERSION, secret, name });
    };
  }

  press(element: string, kind: InputKind): boolean {
    if (this.snap.phase !== 'online') return false;
    const seq = ++this.seq;
    const timer = window.setTimeout(() => this.finishPending(seq, 'error', 'timeout'), ACK_TIMEOUT_MS);
    this.pending.set(seq, { element, timer });
    return this.sendRaw({ t: 'input', element, seq, kind });
  }

  // ---- socket handling ----

  private url(): string {
    return `${window.location.protocol === 'https:' ? 'wss' : 'ws'}://${window.location.host}/ws`;
  }

  private open(): WebSocket {
    const ws = new WebSocket(this.url());
    this.ws = ws;
    this.connectTimer = window.setTimeout(() => {
      if (this.ws === ws && ws.readyState !== WebSocket.OPEN) ws.close();
    }, CONNECT_TIMEOUT_MS);
    ws.onmessage = (ev) => {
      if (this.ws === ws && typeof ev.data === 'string') this.onMessage(ev.data);
    };
    ws.onclose = () => {
      if (this.ws === ws) this.onClosed();
    };
    ws.onerror = () => undefined;
    return ws;
  }

  private connect(): void {
    window.clearTimeout(this.reconnectTimer);
    if (!this.token) {
      this.set({ phase: 'unpaired' });
      return;
    }
    this.cleanupSocket();
    this.pairingSocket = false;
    this.set({ phase: this.everOnline ? 'offline' : 'connecting', attempt: this.attempt });
    const ws = this.open();
    ws.onopen = () => {
      window.clearTimeout(this.connectTimer);
      this.sendRaw({ t: 'hello', v: PROTOCOL_VERSION, token: this.token ?? '' });
    };
  }

  private sendRaw(msg: ClientMsg): boolean {
    if (this.ws?.readyState !== WebSocket.OPEN) return false;
    this.ws.send(JSON.stringify(msg));
    return true;
  }

  private cleanupSocket(): void {
    window.clearTimeout(this.connectTimer);
    window.clearInterval(this.pingTimer);
    window.clearTimeout(this.pongDeadline);
    const ws = this.ws;
    this.ws = null;
    if (ws) {
      ws.onclose = null;
      ws.onmessage = null;
      try {
        ws.close();
      } catch {
        /* already closed */
      }
    }
    // Presses that were in flight are never replayed.
    this.pending.forEach((p) => window.clearTimeout(p.timer));
    this.pending.clear();
  }

  private onClosed(): void {
    this.cleanupSocket();
    if (this.pairingSocket && this.snap.phase === 'pairing') {
      this.set({ phase: 'unpaired', pairError: 'network', verify: null });
      return;
    }
    if (!this.token) return;
    this.set({ phase: this.everOnline ? 'offline' : 'connecting', feedback: {} });
    const delay = backoffDelay(this.attempt++);
    this.set({ attempt: this.attempt });
    window.clearTimeout(this.reconnectTimer);
    this.reconnectTimer = window.setTimeout(() => this.connect(), delay);
  }

  private onMessage(text: string): void {
    const msg = parseServerMsg(text);
    if (!msg) return;
    switch (msg.t) {
      case 'pairPending':
        this.set({ verify: msg.verify });
        break;
      case 'pairDenied':
        this.cleanupSocket();
        this.set({ phase: 'unpaired', pairError: msg.code, verify: null });
        break;
      case 'paired':
        this.token = msg.token;
        storage()?.setItem(TOKEN_KEY, msg.token);
        storage()?.setItem(NAME_KEY, msg.deviceName);
        this.invite = null;
        this.pairingSocket = false;
        const showGuide = storage()?.getItem(GUIDE_KEY) !== '1' && !isStandalone();
        this.set({
          hasInvite: false,
          hasSavedDevice: true,
          deviceName: msg.deviceName,
          verify: null,
          guide: showGuide,
        });
        this.sendRaw({ t: 'hello', v: PROTOCOL_VERSION, token: msg.token });
        break;
      case 'welcome':
        this.everOnline = true;
        this.attempt = 0;
        this.invite = null;
        this.set({ phase: 'online', profile: msg.profile, deviceName: msg.deviceName, attempt: 0, hasInvite: false });
        this.startHeartbeat();
        break;
      case 'profile':
        this.set({ profile: msg.profile, feedback: {} });
        break;
      case 'pong':
        window.clearTimeout(this.pongDeadline);
        break;
      case 'ack':
        this.onAck(msg.seq, msg.status, msg.code);
        break;
      case 'revoked':
        this.forgetDevice();
        break;
      case 'error':
        if (msg.code === 'unauthorized' && !this.pairingSocket) this.forgetDevice();
        break;
    }
  }

  private forgetDevice(): void {
    storage()?.removeItem(TOKEN_KEY);
    this.token = null;
    this.everOnline = false;
    this.cleanupSocket();
    this.set({ phase: 'unpaired', revoked: true, hasSavedDevice: false, profile: null, feedback: {} });
  }

  // ---- heartbeat and wake-up ----

  private startHeartbeat(): void {
    window.clearInterval(this.pingTimer);
    this.pingTimer = window.setInterval(() => this.ping(PONG_TIMEOUT_MS), PING_EVERY_MS);
  }

  private ping(deadline: number): void {
    if (!this.sendRaw({ t: 'ping', n: ++this.nextPing })) return;
    window.clearTimeout(this.pongDeadline);
    this.pongDeadline = window.setTimeout(() => this.ws?.close(), deadline);
  }

  private onVisible = (): void => {
    if (document.visibilityState === 'visible') this.onWake();
  };

  /** Returning from the background: verify the socket quickly or reconnect right away. */
  private onWake = (): void => {
    if (!this.token || this.snap.phase === 'pairing' || this.snap.phase === 'unpaired') return;
    if (this.snap.phase === 'online' && this.ws?.readyState === WebSocket.OPEN) {
      this.ping(2000);
    } else {
      this.attempt = 0;
      this.connect();
    }
  };

  // ---- feedback ----

  private onAck(seq: number, status: 'started' | 'ok' | 'error', code?: string): void {
    const p = this.pending.get(seq);
    if (!p) return;
    if (status === 'started') {
      this.setFeedback(p.element, 'pending');
      return;
    }
    this.finishPending(seq, status, code);
  }

  private finishPending(seq: number, state: 'ok' | 'error', code?: string): void {
    const p = this.pending.get(seq);
    if (!p) return;
    window.clearTimeout(p.timer);
    this.pending.delete(seq);
    this.setFeedback(p.element, state, code, state === 'ok' ? 700 : 1600);
  }

  private setFeedback(element: string, state: FeedbackState, code?: string, clearAfter?: number): void {
    const old = this.feedbackTimers.get(element);
    if (old !== undefined) window.clearTimeout(old);
    this.set({ feedback: { ...this.snap.feedback, [element]: code ? { state, code } : { state } } });
    if (clearAfter) {
      this.feedbackTimers.set(
        element,
        window.setTimeout(() => {
          const { [element]: _gone, ...rest } = this.snap.feedback;
          this.set({ feedback: rest });
        }, clearAfter),
      );
    }
  }
}
