import { icon } from '../utils/icons.js';
import { escapeHtml } from '../utils/format.js';
import { applyTheme, getTheme, toggleTheme } from '../utils/theme.js';

export const NAV_SECTIONS = [
  {
    label: 'Visão geral',
    items: [{ route: 'dashboard', hash: '#/dashboard', icon: 'dashboard', label: 'Dashboard' }],
  },
  {
    label: 'Compromissos',
    items: [
      { route: 'receivables', hash: '#/receivables', icon: 'receivable', label: 'Recebimentos' },
      { route: 'payables', hash: '#/payables', icon: 'payable', label: 'Pagamentos' },
      { route: 'calendar', hash: '#/calendar', icon: 'calendar', label: 'Calendário' },
    ],
  },
  {
    label: 'Análise',
    items: [
      { route: 'history', hash: '#/history', icon: 'history', label: 'Histórico' },
      { route: 'reports', hash: '#/reports', icon: 'reports', label: 'Relatórios' },
    ],
  },
  {
    label: 'Sistema',
    items: [{ route: 'settings', hash: '#/settings', icon: 'settings', label: 'Configurações' }],
  },
];

function navTemplate() {
  return NAV_SECTIONS.map(
    (section) => `
      <div class="nav-section">
        <span class="nav-section-label">${escapeHtml(section.label)}</span>
        ${section.items
          .map(
            (item) => `
              <a href="${item.hash}" class="nav-link" data-route="${item.route}">
                ${icon(item.icon, 19)}
                <span>${escapeHtml(item.label)}</span>
              </a>
            `,
          )
          .join('')}
      </div>
    `,
  ).join('');
}

function updateThemeToggle(theme) {
  const button = document.getElementById('theme-toggle');
  if (!button) return;
  const isDark = theme === 'dark';
  button.innerHTML = icon(isDark ? 'sun' : 'moon', 19);
  const label = isDark ? 'Ativar tema claro' : 'Ativar tema escuro';
  button.title = label;
  button.setAttribute('aria-label', label);
}

export function mountShell(root) {
  root.innerHTML = `
    <div class="app-shell">
      <aside class="sidebar" id="sidebar" aria-label="Navegação principal">
        <div class="sidebar-brand">
          <img src="./assets/logo.svg" alt="" class="brand-logo" width="38" height="38">
          <div class="brand-text">
            <span class="brand-name">Meu Fluxo</span>
            <span class="brand-tagline">Finanças pessoais</span>
          </div>
        </div>
        <nav class="sidebar-nav">${navTemplate()}</nav>
        <div class="sidebar-footer">
          <div class="local-badge">
            ${icon('shield', 18)}
            <div>
              <strong>100% local e offline</strong>
              <small>Seus dados ficam somente neste computador.</small>
            </div>
          </div>
        </div>
      </aside>
      <button type="button" class="sidebar-overlay" id="sidebar-overlay" aria-label="Fechar menu" tabindex="-1"></button>
      <div class="app-main">
        <header class="topbar">
          <div class="topbar-left">
            <button type="button" class="btn-icon topbar-menu" id="sidebar-toggle" aria-label="Abrir menu">${icon('menu', 20)}</button>
            <div class="topbar-title">
              <h1 id="page-title">Dashboard</h1>
              <p id="page-subtitle"></p>
            </div>
          </div>
          <div class="topbar-actions">
            <button type="button" class="btn btn-primary topbar-new" id="global-new-commitment" title="Novo compromisso" aria-label="Novo compromisso">
              ${icon('plus', 18)}
              <span class="topbar-new-label">Novo compromisso</span>
            </button>
            <button type="button" class="btn-icon theme-toggle" id="theme-toggle" aria-label="Alternar tema"></button>
          </div>
        </header>
        <main class="page-root" id="page-root" tabindex="-1"></main>
      </div>
    </div>
  `;

  applyTheme(getTheme());
  updateThemeToggle(getTheme());

  const sidebar = root.querySelector('#sidebar');
  const overlay = root.querySelector('#sidebar-overlay');
  const toggleButton = root.querySelector('#sidebar-toggle');
  const titleEl = root.querySelector('#page-title');
  const subtitleEl = root.querySelector('#page-subtitle');
  const pageRoot = root.querySelector('#page-root');

  const closeSidebar = () => document.body.classList.remove('sidebar-open');
  const openSidebar = () => document.body.classList.add('sidebar-open');

  toggleButton.addEventListener('click', () => {
    if (document.body.classList.contains('sidebar-open')) closeSidebar();
    else openSidebar();
  });
  overlay.addEventListener('click', closeSidebar);
  sidebar.querySelectorAll('.nav-link').forEach((link) => {
    link.addEventListener('click', closeSidebar);
  });
  root.querySelector('#theme-toggle').addEventListener('click', () => {
    const theme = toggleTheme();
    import('../services/api.js')
      .then(({ api }) => api.getSettings())
      .then((settings) => api.saveSettings({ ...settings, theme }))
      .catch(() => {
        /* preferência visual local continua aplicada */
      });
  });
  window.addEventListener('meu-fluxo:theme-changed', (event) => updateThemeToggle(event.detail));
  window.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') closeSidebar();
  });

  return {
    pageRoot,
    setTitle(title, subtitle = '') {
      titleEl.textContent = title;
      subtitleEl.textContent = subtitle;
      subtitleEl.hidden = !subtitle;
      document.title = `${title} · Meu Fluxo`;
    },
    setActiveRoute(route) {
      root.querySelectorAll('.nav-link').forEach((link) => {
        if (link.dataset.route === route) link.setAttribute('aria-current', 'page');
        else link.removeAttribute('aria-current');
      });
      closeSidebar();
    },
    closeSidebar,
  };
}
