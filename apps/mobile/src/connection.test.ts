import { describe, expect, it } from 'vitest';
import { backoffDelay, defaultDeviceName, detectPlatform } from './connection';

describe('detectPlatform', () => {
  it('tells iOS, iPadOS, Android and desktop apart', () => {
    expect(detectPlatform('Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)')).toBe('ios');
    expect(detectPlatform('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 5)).toBe('ios');
    expect(detectPlatform('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 0)).toBe('other');
    expect(detectPlatform('Mozilla/5.0 (Linux; Android 14; Pixel 8) Mobile')).toBe('android');
    expect(detectPlatform('Mozilla/5.0 (Windows NT 10.0)')).toBe('other');
  });
});

describe('backoffDelay', () => {
  it('grows and then stays capped (with +-20% jitter)', () => {
    const mid = () => 0.5;
    expect([0, 1, 2, 3, 4].map((a) => backoffDelay(a, mid))).toEqual([300, 600, 1200, 2500, 4000]);
    expect(backoffDelay(50, mid)).toBe(4000);
  });

  it('stays inside the jitter window', () => {
    expect(backoffDelay(4, () => 0)).toBe(3200);
    expect(backoffDelay(4, () => 0.999)).toBeLessThanOrEqual(4800);
  });
});

describe('defaultDeviceName', () => {
  it('recognises common devices', () => {
    expect(defaultDeviceName('Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)')).toBe('iPhone');
    expect(defaultDeviceName('Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X)')).toBe('iPad');
    expect(defaultDeviceName('Mozilla/5.0 (Linux; Android 14; Pixel 8) Mobile Safari/537.36')).toBe('Android phone');
    expect(defaultDeviceName('Mozilla/5.0 (Windows NT 10.0)')).toBe('Browser');
  });
});
