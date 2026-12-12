import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { clientMsg, parseServerMsg, serverMsg } from './index';

function fixture(name: string): unknown[] {
  const url = new URL(`../../../crates/deck-protocol/fixtures/${name}`, import.meta.url);
  return JSON.parse(readFileSync(fileURLToPath(url), 'utf8')) as unknown[];
}

describe('golden fixtures shared with Rust', () => {
  it('parses every client message', () => {
    for (const m of fixture('client_messages.json')) expect(clientMsg.parse(m)).toEqual(m);
  });

  it('parses every server message', () => {
    for (const m of fixture('server_messages.json')) expect(serverMsg.parse(m)).toEqual(m);
  });
});

describe('strictness', () => {
  it('rejects unknown fields so a phone cannot smuggle commands', () => {
    expect(clientMsg.safeParse({ t: 'input', element: 'x', seq: 1, kind: 'tap', command: 'calc' }).success).toBe(false);
  });

  it('rejects garbage frames', () => {
    expect(parseServerMsg('not json')).toBeNull();
    expect(parseServerMsg('{"t":"nope"}')).toBeNull();
  });
});
