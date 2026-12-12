import { z } from 'zod';

/** Must equal `PROTOCOL_VERSION` in crates/deck-protocol/src/lib.rs. */
export const PROTOCOL_VERSION = 1;

export const inputKind = z.enum(['tap', 'longPress', 'down', 'up']);
export type InputKind = z.infer<typeof inputKind>;

export const clientMsg = z.discriminatedUnion('t', [
  z.strictObject({ t: z.literal('hello'), v: z.number().int(), token: z.string() }),
  z.strictObject({ t: z.literal('pairRequest'), v: z.number().int(), secret: z.string(), name: z.string() }),
  z.strictObject({ t: z.literal('ping'), n: z.number().int() }),
  z.strictObject({ t: z.literal('input'), element: z.string(), seq: z.number().int(), kind: inputKind }),
]);
export type ClientMsg = z.infer<typeof clientMsg>;

const appearance = z.strictObject({
  title: z.string(),
  icon: z.string().optional(),
  color: z.string().optional(),
});

const gestures = z.strictObject({ tap: z.boolean(), longPress: z.boolean(), down: z.boolean(), up: z.boolean() });

const publicElement = z.strictObject({
  id: z.string(),
  col: z.number().int(),
  row: z.number().int(),
  colSpan: z.number().int(),
  rowSpan: z.number().int(),
  kind: z.enum(['button', 'folder', 'back']),
  target: z.string().optional(),
  appearance,
  on: gestures,
});

const publicPage = z.strictObject({
  id: z.string(),
  cols: z.number().int(),
  rows: z.number().int(),
  elements: z.array(publicElement),
});

const publicFolder = z.strictObject({ id: z.string(), name: z.string(), pages: z.array(publicPage) });

export const publicProfile = z.strictObject({
  id: z.string(),
  name: z.string(),
  rootFolder: z.string(),
  folders: z.array(publicFolder),
});
export type PublicProfile = z.infer<typeof publicProfile>;
export type PublicPage = z.infer<typeof publicPage>;
export type PublicElement = z.infer<typeof publicElement>;

export const ackStatus = z.enum(['started', 'ok', 'error']);
export type AckStatus = z.infer<typeof ackStatus>;

export const serverMsg = z.discriminatedUnion('t', [
  z.strictObject({
    t: z.literal('welcome'),
    v: z.number().int(),
    deviceId: z.string(),
    deviceName: z.string(),
    brand: z.string(),
    profile: publicProfile,
  }),
  z.strictObject({ t: z.literal('pairPending'), verify: z.string() }),
  z.strictObject({ t: z.literal('paired'), token: z.string(), deviceName: z.string() }),
  z.strictObject({ t: z.literal('pairDenied'), code: z.string() }),
  z.strictObject({ t: z.literal('pong'), n: z.number().int() }),
  z.strictObject({
    t: z.literal('ack'),
    seq: z.number().int(),
    status: ackStatus,
    code: z.string().optional(),
    latencyUs: z.number().int().optional(),
  }),
  z.strictObject({ t: z.literal('error'), code: z.string() }),
  z.strictObject({ t: z.literal('revoked') }),
  z.strictObject({ t: z.literal('profile'), profile: publicProfile }),
]);
export type ServerMsg = z.infer<typeof serverMsg>;

/** Parses a server frame; returns null for anything that does not match the protocol. */
export function parseServerMsg(text: string): ServerMsg | null {
  try {
    const r = serverMsg.safeParse(JSON.parse(text));
    return r.success ? r.data : null;
  } catch {
    return null;
  }
}

// ---- Desktop view types (Tauri commands). Mirrors crates/deck-core/src/views.rs. ----

export const errorView = z.object({ code: z.string(), detail: z.string().optional() });
export type ErrorView = z.infer<typeof errorView>;

export const serverStatus = z.object({
  running: z.boolean(),
  ip: z.string().nullable(),
  port: z.number(),
  url: z.string().nullable(),
  error: errorView.nullable(),
});
export type ServerStatus = z.infer<typeof serverStatus>;

export const adapterView = z.object({
  name: z.string(),
  ip: z.string(),
  recommended: z.boolean(),
  kind: z.string(),
});
export type AdapterView = z.infer<typeof adapterView>;

export const pairingView = z.object({
  url: z.string(),
  code: z.string(),
  expiresInSecs: z.number(),
  qrSvg: z.string(),
});
export type PairingView = z.infer<typeof pairingView>;

export const pendingPairing = z.object({
  id: z.string(),
  name: z.string(),
  ip: z.string(),
  userAgent: z.string(),
  verify: z.string(),
  expiresInSecs: z.number(),
});
export type PendingPairing = z.infer<typeof pendingPairing>;

export const deviceView = z.object({
  id: z.string(),
  name: z.string(),
  createdAt: z.number(),
  lastSeen: z.number().nullable(),
  lastIp: z.string().nullable(),
  connected: z.boolean(),
  profileId: z.string(),
  profileName: z.string().nullable(),
});
export type DeviceView = z.infer<typeof deviceView>;

export const settingsView = z.object({
  bindIp: z.string().nullable(),
  port: z.number(),
  language: z.string(),
});
export type SettingsView = z.infer<typeof settingsView>;

export const checkResult = z.object({ id: z.string(), ok: z.boolean(), detail: z.string().nullable() });
export type CheckResult = z.infer<typeof checkResult>;

export const firewallView = z.object({
  ruleName: z.string(),
  ruleExists: z.boolean(),
  networkCategory: z.string().nullable(),
});
export type FirewallView = z.infer<typeof firewallView>;

export const startupReport = z.object({ config: z.string(), devices: z.string(), dataDir: z.string() });
export type StartupReport = z.infer<typeof startupReport>;

export const coreEvent = z.discriminatedUnion('kind', [
  z.object({ kind: z.literal('pairingRequested'), id: z.string() }),
  z.object({ kind: z.literal('pairingChanged') }),
  z.object({ kind: z.literal('devicesChanged') }),
  z.object({ kind: z.literal('serverChanged') }),
]);
export type CoreEvent = z.infer<typeof coreEvent>;
