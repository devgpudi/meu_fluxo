import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import { debounce, escapeHtml, formatBRL, plural } from '../utils/format.js';
import { emptyState, loadingBlock } from '../utils/dom.js';
import { showToast } from '../components/toast.js';
import { openNewCommitmentFlow } from '../components/new-commitment.js';
import { attachCommitmentActions, commitmentRow } from '../components/commitment-actions.js';

function statsTemplate(items) {
  const doneReceivable = items
    .filter((item) => item.type === 'receivable' && item.displayStatus === 'done')
    .reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const donePayable = items
    .filter((item) => item.type === 'payable' && item.displayStatus === 'done')
    .reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const result = doneReceivable - donePayable;
  return `
    <span class="inline-stat"><span>Resultados</span><strong>${items.length}</strong></span>
    <span class="inline-stat"><span>Recebido</span><strong class="amount-receivable">${formatBRL(doneReceivable)}</strong></span>
    <span class="inline-stat"><span>Pago</span><strong class="amount-payable">${formatBRL(donePayable)}</strong></span>
    <span class="inline-stat"><span>Saldo realizado</span><strong class="${result >= 0 ? 'amount-receivable' : 'amount-payable'}">${formatBRL(result)}</strong></span>
  `;
}

export async function render(root, shell) {
  shell.setTitle('Histórico', 'Consulte todos os compromissos já cadastrados');

  const defaultFilters = () => ({
    type: '',
    status: 'all',
    categoryId: '',
    search: '',
    startDate: '',
    endDate: '',
    sortDesc: true,
    limit: 1000,
  });

  let filters = defaultFilters();
  let items = [];
  let categories = [];
  let requestId = 0;
  let destroyed = false;

  root.innerHTML = `
    <section class="page history-page" id="history-page">
      <div class="page-head">
        <div>
          <h2 class="page-heading">Histórico completo</h2>
          <p class="page-subheading">Pesquise e filtre recebimentos e pagamentos por status, categoria e período.</p>
        </div>
        <button type="button" class="btn btn-primary" data-new-history>
          ${icon('plus', 18)} Novo compromisso
        </button>
      </div>

      <div class="list-summary">
        <span class="list-count" id="history-count">Carregando...</span>
        <div class="inline-stats" id="history-stats"></div>
      </div>

      <div class="card filter-card">
        <div class="search-field">
          <span class="search-icon">${icon('search', 17)}</span>
          <input type="search" id="history-search" placeholder="Buscar por descrição, categoria ou observação..." aria-label="Buscar no histórico" autocomplete="off">
        </div>
        <div class="filter-grid filter-grid-history">
          <div class="field">
            <label for="history-type">Tipo</label>
            <select id="history-type">
              <option value="">Todos os tipos</option>
              <option value="receivable">Recebimentos</option>
              <option value="payable">Pagamentos</option>
            </select>
          </div>
          <div class="field">
            <label for="history-status">Status</label>
            <select id="history-status">
              <option value="all" selected>Todos os status</option>
              <option value="pending">Pendentes</option>
              <option value="overdue">Em atraso</option>
              <option value="done">Realizados</option>
            </select>
          </div>
          <div class="field">
            <label for="history-category">Categoria</label>
            <select id="history-category">
              <option value="">Todas as categorias</option>
            </select>
          </div>
          <div class="field">
            <label for="history-start">Vencimento de</label>
            <input type="date" id="history-start">
          </div>
          <div class="field">
            <label for="history-end">Vencimento até</label>
            <input type="date" id="history-end">
          </div>
          <div class="field">
            <label for="history-sort">Ordenação</label>
            <select id="history-sort">
              <option value="desc" selected>Mais recentes primeiro</option>
              <option value="asc">Mais antigos primeiro</option>
            </select>
          </div>
          <button type="button" class="btn btn-ghost filter-clear" id="history-clear">${icon('x', 15)} Limpar filtros</button>
        </div>
      </div>

      <div id="history-list">${loadingBlock('Carregando histórico...')}</div>
    </section>
  `;

  const page = root.querySelector('#history-page');
  const searchInput = page.querySelector('#history-search');
  const typeSelect = page.querySelector('#history-type');
  const statusSelect = page.querySelector('#history-status');
  const categorySelect = page.querySelector('#history-category');
  const startInput = page.querySelector('#history-start');
  const endInput = page.querySelector('#history-end');
  const sortSelect = page.querySelector('#history-sort');
  const listContainer = page.querySelector('#history-list');
  const countEl = page.querySelector('#history-count');
  const statsEl = page.querySelector('#history-stats');

  const acceptsKind = (category, type) =>
    !type || category.kind === 'both' || category.kind === type;

  const renderCategories = () => {
    const type = typeSelect.value;
    const compatible = categories.filter((category) => acceptsKind(category, type));
    const selected = compatible.some((category) => String(category.id) === categorySelect.value)
      ? categorySelect.value
      : '';
    categorySelect.innerHTML = [
      '<option value="">Todas as categorias</option>',
      ...compatible.map(
        (category) => `<option value="${category.id}">${escapeHtml(category.name)}</option>`,
      ),
    ].join('');
    categorySelect.value = selected;
  };

  const renderList = () => {
    countEl.textContent = `${plural(items.length, 'registro encontrado', 'registros encontrados')}${items.length >= 1000 ? ' (limite de 1.000 resultados — refine os filtros)' : ''}`;
    statsEl.innerHTML = items.length ? statsTemplate(items) : '';

    if (!items.length) {
      listContainer.innerHTML = `
        <div class="card">
          ${emptyState(
            'history',
            'Nenhum registro encontrado',
            'Ajuste os filtros de pesquisa ou registre um novo compromisso.',
            `<button type="button" class="btn btn-primary" data-new-history>${icon('plus', 17)} Novo compromisso</button>`,
          )}
        </div>
      `;
      return;
    }

    listContainer.innerHTML = `<div class="list-stack card list-card">${items.map((item) => commitmentRow(item)).join('')}</div>`;
  };

  const load = async (quiet = false) => {
    const current = ++requestId;
    if (!quiet) listContainer.innerHTML = loadingBlock('Carregando histórico...');
    try {
      const payload = {
        type: filters.type || null,
        status: filters.status,
        categoryId: filters.categoryId === '' || filters.categoryId === null ? null : Number(filters.categoryId),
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
            <h3>Não foi possível carregar o histórico</h3>
            <p>${escapeHtml(error.message)}</p>
            <button type="button" class="btn btn-secondary" data-history-retry>${icon('undo', 16)} Tentar novamente</button>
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
      type: typeSelect.value,
      status: statusSelect.value,
      categoryId: categorySelect.value ? Number(categorySelect.value) : '',
      search: searchInput.value.trim(),
      startDate,
      endDate,
      sortDesc: sortSelect.value === 'desc',
    };
    load(false);
  };

  const debouncedSearch = debounce(applyFilters, 320);
  const refresh = () => load(true);

  typeSelect.addEventListener('change', () => {
    renderCategories();
    applyFilters();
  });
  statusSelect.addEventListener('change', applyFilters);
  categorySelect.addEventListener('change', applyFilters);
  startInput.addEventListener('change', applyFilters);
  endInput.addEventListener('change', applyFilters);
  sortSelect.addEventListener('change', applyFilters);
  searchInput.addEventListener('input', debouncedSearch);

  page.querySelector('#history-clear').addEventListener('click', () => {
    filters = defaultFilters();
    searchInput.value = '';
    typeSelect.value = '';
    statusSelect.value = 'all';
    startInput.value = '';
    endInput.value = '';
    sortSelect.value = 'desc';
    categorySelect.value = '';
    renderCategories();
    load(false);
  });

  page.addEventListener('click', async (event) => {
    if (event.target.closest('[data-new-history]')) {
      await openNewCommitmentFlow(null, refresh);
      return;
    }
    if (event.target.closest('[data-history-retry]')) load(false);
  });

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
