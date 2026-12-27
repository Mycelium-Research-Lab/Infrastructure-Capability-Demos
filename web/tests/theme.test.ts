import { describe, expect, it } from 'vitest';
import { applyTheme, readStoredTheme, THEME_STORAGE_KEY } from '../src/theme';

describe('theme', () => {
  it('persists Command Dark under mycelium-b3a-theme', () => {
    applyTheme('command-dark');
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('command-dark');
    expect(document.documentElement.getAttribute('data-theme')).toBe('command-dark');
    expect(readStoredTheme()).toBe('command-dark');
  });

  it('defaults to Daylight Technical', () => {
    localStorage.removeItem(THEME_STORAGE_KEY);
    expect(readStoredTheme()).toBe('daylight');
    applyTheme('daylight');
    expect(document.documentElement.getAttribute('data-theme')).toBe('daylight');
  });
});
