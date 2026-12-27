// Purpose:         Daylight Technical / Command Dark toggle persisted in localStorage.
// Requirement IDs: REQ-UI-001
// Invariants:      Key is mycelium-b3a-theme. Default is daylight. No paint flash.
// Failure Modes:   Storage exceptions fall back to Daylight Technical.
// Bounded Context: Presentation

export const THEME_STORAGE_KEY = 'mycelium-b3a-theme';

export type MyceliumTheme = 'daylight' | 'command-dark';

export function readStoredTheme(): MyceliumTheme {
  try {
    return localStorage.getItem(THEME_STORAGE_KEY) === 'command-dark' ? 'command-dark' : 'daylight';
  } catch {
    return 'daylight';
  }
}

export function applyTheme(theme: MyceliumTheme): void {
  const next: MyceliumTheme = theme === 'command-dark' ? 'command-dark' : 'daylight';
  document.documentElement.setAttribute('data-theme', next);
  document.documentElement.style.colorScheme = next === 'command-dark' ? 'dark' : 'light';
  try {
    localStorage.setItem(THEME_STORAGE_KEY, next);
  } catch {
    // Private mode can block storage; the in-session attribute still applies.
  }
}

export function wireThemeToggle(): void {
  const daylight = document.getElementById('theme-daylight');
  const command = document.getElementById('theme-command');
  const status = document.getElementById('theme-status');
  const live = document.getElementById('live-status');

  const paint = (theme: MyceliumTheme): void => {
    applyTheme(theme);
    daylight?.classList.toggle('is-active', theme === 'daylight');
    command?.classList.toggle('is-active', theme === 'command-dark');
    daylight?.setAttribute('aria-pressed', theme === 'daylight' ? 'true' : 'false');
    command?.setAttribute('aria-pressed', theme === 'command-dark' ? 'true' : 'false');
    const label = theme === 'command-dark' ? 'Theme: Command Dark' : 'Theme: Daylight Technical';
    if (status) status.textContent = label;
    if (live) live.textContent = label;
  };

  paint(readStoredTheme());
  daylight?.addEventListener('click', () => paint('daylight'));
  command?.addEventListener('click', () => paint('command-dark'));
  window.addEventListener('storage', (event: StorageEvent) => {
    if (event.key !== THEME_STORAGE_KEY) return;
    paint(event.newValue === 'command-dark' ? 'command-dark' : 'daylight');
  });
}
