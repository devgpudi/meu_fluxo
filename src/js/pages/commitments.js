import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import { debounce, escapeHtml, formatBRL, plural } from '../utils/format.js';
import { emptyState, loadingBlock } from '../utils/dom.js';
import { showToast } from '../components/toast.js';
import { openNewCommitmentFlow } from '../components/new-commitment.js';
import { attachCommitmentActions, commitmentRow } from '../components/commitment-actions.js';

const LABELS = {
  receivable: {
    singular: 'recebimento',
    plural: 'Recebimentos',
    title: 'Recebimentos',
    description: 'Acompanhe tudo o que você tem a receber, com status, prazos e recorrências.',
    newLabel: 'Novo recebimento',
    emptyTitle: 'Nenhum recebimento encontrado',
    emptyText: 'Ajuste os filtros ou registre um novo valor a receber.',
    icon: 'receivable',
  },
  payable: {
    singular: 'pagamento',
    plural: 'Pagamentos',
    title: 'Pagamentos',
    description: 'Organize suas contas e despesas, com status, prazos e recorrências.',
    newLabel: 'Novo pagamento',
    emptyTitle: 'Nenhum pagamento encontrado',
    emptyText: 'Ajuste os filtros ou registre uma nova conta a pagar.',
    icon: 'payable',
  },
};

function statsTemplate(items) {
  const total = items.reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const done = items
    .filter((item) => item.displayStatus === 'done')
    .reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const pending = total - done;
  return `
    <span class="inline-stat"><span>Resultados</span><strong>${items.length}</strong></span>
    <span class="inline-stat"><span>Em aberto</span><strong>${formatBRL(pending)}</strong></span>
    <span class="inline-stat"><span>Realizado</span><strong>${formatBRL(done)}</strong></span>
  `;
}

export async function renderCommitmentsPage(root, shell, type) {
  const labels = LABELS[type] || LABELS.payable;
  shell.setTitle(labels.title, 'Gerencie seus compromissos financeiros');

  const defaultFilters = () => ({
    type,
    status: 'pending',
    categoryId: '',
    search: '',
    startDate: '',
    endDate: '',
    sortDesc: false,
    limit: 1000,
  });

  let filters = defaultFilters();
  let items = [];
  let categories = [];
  let requestId = 0;
  let destroyed = false;

  root.innerHTML = `
    <section class="page commitments-page" id="commitments-page">
      <div class="page-head">
        <div>
          <h2 class="page-heading">${labels.title}</h2>
          <p class="page-subheading">${labels.description}</p>
        </div>
        <button type="button" class="btn btn-primary" data-new-type="${type}">
          ${icon('plus', 18)} ${labels.newLabel}
        </button>
      </div>

      <div class="list-summary">
        <span class="list-count" id="commit-count">Carregando...</span>
        <div class="inline-stats" id="commit-stats"></div>
      </div>

      <div class="card filter-card">
        <div class="search-field">
          <span class="search-icon">${icon('search', 17)}</span>
          <input type="search" id="commit-search" placeholder="Buscar por descrição, categoria ou observação..." aria-label="Buscar compromissos" autocomplete="off">
        </div>
        <div class="filter-grid">
          <div class="field">
            <label for="commit-status">Status</label>
            <select id="commit-status">
              <option value="pending" selected>Pendentes</option>
              <option value="overdue">Em atraso</option>
              <option value="done">Realizados</option>
              <option value="all">Todos os status</option>
            </select>
          </div>
          <div class="field">
            <label for="commit-category">Categoria</label>
            <select id="commit-category">
              <option value="">Todas as categorias</option>
            </select>
          </div>
          <div class="field">
            <label for="commit-start">Vencimento de</label>
            <input type="date" id="commit-start">
          </div>
          <div class="field">
            <label for="commit-end">Vencimento até</label>
            <input type="date" id="commit-end">
          </div>
          <button type="button" class="btn btn-ghost filter-clear" id="commit-clear">${icon('x', 15)} Limpar filtros</button>
        </div>
      </div>

      <div id="commit-list">${loadingBlock('Carregando compromissos...')}</div>
    </section>
  `;

  const page = root.querySelector('#commitments-page');
  const searchInput = page.querySelector('#commit-search');
  const statusSelect = page.querySelector('#commit-status');
  const categorySelect = page.querySelector('#commit-category');
  const startInput = page.querySelector('#commit-start');
  const endInput = page.querySelector('#commit-end');
  const listContainer = page.querySelector('#commit-list');
  const countEl = page.querySelector('#commit-count');
  const statsEl = page.querySelector('#commit-stats');

  const renderCategories = () => {
    const compatible = categories.filter(
      (category) => category.kind === 'both' || category.kind === type,
    );
    categorySelect.innerHTML = [
      '<option value="">Todas as categorias</option>',
      ...compatible.map(
        (category) =>
          `<option value="${category.id}">${escapeHtml(category.name)}</option>`,
      ),
    ].join('');
    categorySelect.value = filters.categoryId;
  };

  const renderList = () => {
    countEl.textContent = `${plural(items.length, 'compromisso encontrado', 'compromissos encontrados')}${filters.status === 'pending' ? ' em aberto' : ''}`;
    statsEl.innerHTML = items.length ? statsTemplate(items) : '';

    if (!items.length) {
      listContainer.innerHTML = `
        <div class="card">
          ${emptyState(
            labels.icon,
            labels.emptyTitle,
            labels.emptyText,
            `<button type="button" class="btn btn-primary" data-new-type="${type}">${icon('plus', 17)} ${labels.newLabel}</button>`,
          )}
        </div>
      `;
      return;
    }

    listContainer.innerHTML = `<div class="list-stack card list-card">${items.map((item) => commitmentRow(item)).join('')}</div>`;
  };

  const load = async (quiet = false) => {
    const current = ++requestId;
    if (!quiet) listContainer.innerHTML = loadingBlock('Carregando compromissos...');
    try {
      const payload = {
        type: filters.type,
        status: filters.status,
        categoryId:
          filters.categoryId === '' || filters.categoryId === null
            ? null
            : Number(filters.categoryId),
        search: filters.search || null,
        startDate: filters.startDate || null,
        endDate: filters.endDate || null,
        sortDesc: filters.sortDesc,
        limit: filters.limit,
      };
      const result = await api.listTransactions(payload);
      if (destroyed || current !== requestId) return;
      items = Array.isArray(result) ? result : [];
      renderList();
    } catch (error) {
      if (destroyed || current !== requestId) return;
      if (quiet) {
        showToast(error.message, 'error');
        return;
      }
      listContainer.innerHTML = `
        <div class="card">
          <div class="empty-state error-state">
            <div class="empty-icon">${icon('alert', 26)}</div>
            <h3>Não foi possível carregar os compromissos</h3>
            <p>${escapeHtml(error.message)}</p>
            <button type="button" class="btn btn-secondary" data-retry-commitments>${icon('undo', 16)} Tentar novamente</button>
          </div>
        </div>
      `;
    }
  };

  const applyFilters = () => {
    const startDate = startInput.value || '';
    const endDate = endInput.value || '';
    if (startDate && endDate && startDate > endDate) {
      showToast('A data inicial do período não pode ser posterior à data final.', 'error');
      return;
    }
    filters = {
      ...filters,
      status: statusSelect.value,
      categoryId: categorySelect.value ? Number(categorySelect.value) : '',
      search: searchInput.value.trim(),
      startDate,
      endDate,
    };
    load(false);
  };

  const debouncedSearch = debounce(applyFilters, 320);

  const resetControls = () => {
    const fresh = defaultFilters();
    searchInput.value = fresh.search;
    statusSelect.value = fresh.status;
    categorySelect.value = fresh.categoryId;
    startInput.value = fresh.startDate;
    endInput.value = fresh.endDate;
  };

  statusSelect.addEventListener('change', applyFilters);
  categorySelect.addEventListener('change', applyFilters);
  startInput.addEventListener('change', applyFilters);
  endInput.addEventListener('change', applyFilters);
  searchInput.addEventListener('input', debouncedSearch);
  page.querySelector('#commit-clear').addEventListener('click', () => {
    filters = defaultFilters();
    resetControls();
    load(false);
  });

  page.addEventListener('click', async (event) => {
    const newButton = event.target.closest('[data-new-type]');
    if (newButton) {
      await openNewCommitmentFlow(type, refresh);
      return;
    }
    if (event.target.closest('[data-retry-commitments]')) {
      load(false);
    }
  });

  const refresh = () => load(true);
  const handleDataChanged = () => load(true);
  window.addEventListener('meu-fluxo:data-changed', handleDataChanged);

  attachCommitmentActions(page, () => items, refresh);

  try {
    categories = await api.listCategories();
  } catch (error) {
    showToast(error.message, 'error');
  }
  renderCategories();
  await load(false);

  return {
    destroy() {
      destroyed = true;
      window.removeEventListener('meu-fluxo:data-changed', handleDataChanged);
    },
  };
}
