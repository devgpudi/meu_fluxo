import { mountShell } from './layouts/app-shell.js';
import { api } from './services/api.js';
import { applyTheme } from './utils/theme.js';
import { icon } from './utils/icons.js';
import { escapeHtml } from './utils/format.js';
import { openNewCommitmentFlow } from './components/new-commitment.js';
import { render as renderDashboard } from './pages/dashboard.js';
import { renderCommitmentsPage } from './pages/commitments.js';
import { render as renderCalendar } from './pages/calendar.js';
import { render as renderHistory } from './pages/history.js';
import { render as renderReports } from './pages/reports.js';
import { render as renderSettings } from './pages/settings.js';

const ROUTES = {
  dashboard: renderDashboard,
  receivables: (root, shell) => renderCommitmentsPage(root, shell, 'receivable'),
  payables: (root, shell) => renderCommitmentsPage(root, shell, 'payable'),
  calendar: renderCalendar,
  history: renderHistory,
  reports: renderReports,
  settings: renderSettings,
};

const DEFAULT_ROUTE = 'dashboard';

const appRoot = document.getElementById('app');
const shell = mountShell(appRoot);

let activePage = null;
let navigationId = 0;

function currentRouteFromHash() {
  const raw = window.location.hash.replace(/^#\/?/, '').split('?')[0].replace(/\/+$/, '');
  return Object.prototype.hasOwnProperty.call(ROUTES, raw) ? raw : null;
}

async function handleRoute() {
  const route = currentRouteFromHash();
  if (!route) {
    const target = `#/${DEFAULT_ROUTE}`;
    if (window.location.hash !== target) {
      window.location.hash = target;
      return;
    }
  }
  const resolvedRoute = route || DEFAULT_ROUTE;
  const token = ++navigationId;

  if (activePage && typeof activePage.destroy === 'function') {
    try {
      activePage.destroy();
    } catch {
      /* ignore */
    }
  }
  activePage = null;

  shell.setActiveRoute(resolvedRoute);
  shell.setTitle('Meu Fluxo', '');

  const container = document.createElement('div');
  container.className = 'route-view';
  shell.pageRoot.replaceChildren(container);
  shell.pageRoot.scrollTop = 0;

  try {
    const handle = await ROUTES[resolvedRoute](container, shell);
    if (token !== navigationId) {
      if (handle && typeof handle.destroy === 'function') handle.destroy();
      return;
    }
    activePage = handle || null;
  } catch (error) {
    if (token !== navigationId) return;
    const message = error?.message || 'Ocorreu um erro inesperado ao abrir esta tela.';
    container.innerHTML = `
      <section class="page">
        <div class="card">
          <div class="empty-state error-state">
            <div class="empty-icon">${icon('alert', 26)}</div>
            <h3>Não foi possível abrir esta tela</h3>
            <p>${escapeHtml(message)}</p>
            <button type="button" class="btn btn-secondary" data-reload-app>${icon('refresh', 16)} Recarregar aplicativo</button>
          </div>
        </div>
      </section>
    `;
    container.querySelector('[data-reload-app]')?.addEventListener('click', () => window.location.reload());
  }
}

document.getElementById('global-new-commitment')?.addEventListener('click', () => {
  openNewCommitmentFlow();
});

window.addEventListener('hashchange', handleRoute);

api
  .getSettings()
  .then((settings) => {
    if (settings?.theme === 'dark' || settings?.theme === 'light') applyTheme(settings.theme);
  })
  .catch(() => {
    /* executando fora do Tauri ou banco indisponível: mantém tema local */
  });

if (!window.location.hash) {
  window.location.hash = `#/${DEFAULT_ROUTE}`;
} else {
  handleRoute();
}
