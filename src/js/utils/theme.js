const STORAGE_KEY = 'meu-fluxo-theme';

export function getTheme() {
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored === 'light' || stored === 'dark') return stored;
  } catch {
    /* ignore */
  }
  return 'light';
}

export function applyTheme(theme) {
  const normalized = theme === 'dark' ? 'dark' : 'light';
  document.documentElement.dataset.theme = normalized;
  try {
    window.localStorage.setItem(STORAGE_KEY, normalized);
  } catch {
    /* ignore */
  }
  window.dispatchEvent(new CustomEvent('meu-fluxo:theme-changed', { detail: normalized }));
  return normalized;
}

export function toggleTheme() {
  return applyTheme(getTheme() === 'dark' ? 'light' : 'dark');
}
