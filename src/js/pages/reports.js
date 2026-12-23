import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import {
  addMonths,
  currentMonth,
  escapeHtml,
  formatBRL,
  monthBounds,
  monthLabel,
  plural,
  typeLabel,
} from '../utils/format.js';
import { loadingBlock, setButtonLoading } from '../utils/dom.js';
import { showToast } from '../components/toast.js';

const PRESETS = [
  { key: 'month', label: 'Este mês' },
  { key: 'quarter', label: 'Últimos 3 meses' },
  { key: 'year', label: 'Este ano' },
  { key: 'last12', label: 'Últimos 12 meses' },
];

const EXPORT_KINDS = [
  { value: 'comparison', label: 'Comparativo mensal' },
  { value: 'receivables', label: 'Recebimentos do período' },
  { value: 'payables', label: 'Pagamentos do período' },
  { value: 'done', label: 'Compromissos realizados' },
  { value: 'pending', label: 'Compromissos pendentes' },
  { value: 'overdue', label: 'Compromissos em atraso' },
];

function presetRange(key) {
  const month = currentMonth();
  const [year] = month.split('-').map(Number);
  if (key === 'year') return { startDate: `${year}-01-01`, endDate: `${year}-12-31` };
  if (key === 'quarter') {
    return { startDate: `${addMonths(month, -2)}-01`, endDate: monthBounds(month).endDate };
  }
  if (key === 'last12') {
    return { startDate: `${addMonths(month, -11)}-01`, endDate: monthBounds(month).endDate };
  }
  return monthBounds(month);
}

function sideCard(title, side, kind) {
  const amountClass = kind === 'receivable' ? 'amount-receivable' : 'amount-payable';
  return `
    <article class="card report-side-card">
      <div class="card-header">
        <div>
          <h3 class="card-title">${title}</h3>
          <p class="card-subtitle">${plural(Number(side.count || 0), 'compromisso no período', 'compromissos no período')}</p>
        </div>
        <div class="report-side-total ${amountClass}">${formatBRL(side.totalCents)}</div>
      </div>
      <div class="report-side-rows">
        <div class="report-side-row">
          <span class="report-side-label"><span class="legend-dot legend-done"></span> Realizado</span>
          <span class="report-side-count">${plural(Number(side.doneCount || 0), 'item', 'itens')}</span>
          <strong class="${amountClass}">${formatBRL(side.doneCents)}</strong>
        </div>
        <div class="report-side-row">
          <span class="report-side-label"><span class="legend-dot legend-pending"></span> Pendente</span>
          <span class="report-side-count">${plural(Number(side.pendingCount || 0), 'item', 'itens')}</span>
          <strong>${formatBRL(side.pendingCents)}</strong>
        </div>
        <div class="report-side-row ${Number(side.overdueCents || 0) > 0 ? 'is-danger' : ''}">
          <span class="report-side-label"><span class="legend-dot legend-overdue"></span> Em atraso</span>
          <span class="report-side-count">${plural(Number(side.overdueCount || 0), 'item', 'itens')}</span>
          <strong>${formatBRL(side.overdueCents)}</strong>
        </div>
      </div>
    </article>
  `;
}

function monthlyTable(monthly) {
  if (!monthly?.length) {
    return `<div class="mini-empty">${icon('reports', 24)}<p>Nenhum lançamento no período selecionado.</p></div>`;
  }
  return `
    <div class="table-scroll">
      <table class="data-table">
        <thead>
          <tr>
            <th>Mês</th>
            <th class="num">Recebimentos</th>
            <th class="num">Pagamentos</th>
            <th class="num">Resultado</th>
          </tr>
        </thead>
        <tbody>
          ${monthly
            .map(
              (row) => `
                <tr>
                  <td>${escapeHtml(monthLabel(row.month))}</td>
                  <td class="num amount-receivable">${formatBRL(row.receivableCents)}</td>
                  <td class="num amount-payable">${formatBRL(row.payableCents)}</td>
                  <td class="num ${row.resultCents >= 0 ? 'amount-positive' : 'amount-negative'}">${formatBRL(row.resultCents)}</td>
                </tr>
              `,
            )
            .join('')}
        </tbody>
      </table>
    </div>
  `;
}

function categoryTable(categories) {
  if (!categories?.length) {
    return `<div class="mini-empty">${icon('tag', 24)}<p>Nenhuma categoria utilizada no período.</p></div>`;
  }
  return `
    <div class="table-scroll">
      <table class="data-table">
        <thead>
          <tr>
            <th>Categoria</th>
            <th>Tipo</th>
            <th class="num">Qtde.</th>
            <th class="num">Total</th>
            <th class="num">Realizado</th>
            <th class="num">Pendente</th>
          </tr>
        </thead>
        <tbody>
          ${categories
            .map(
              (row) => `
                <tr>
                  <td>
                    <span class="category-cell">
                      <span class="category-dot" style="background:${row.categoryId ? '#64748b' : '#94a3b8'}"></span>
                      ${escapeHtml(row.categoryName)}
                    </span>
                  </td>
                  <td><span class="type-pill type-pill-${row.type}">${typeLabel(row.type)}</span></td>
                  <td class="num">${row.count}</td>
                  <td class="num"><strong>${formatBRL(row.totalCents)}</strong></td>
                  <td class="num">${formatBRL(row.doneCents)}</td>
                  <td class="num">${formatBRL(row.pendingCents)}</td>
                </tr>
              `,
            )
            .join('')}
        </tbody>
      </table>
    </div>
  `;
}

function reportTemplate(data) {
  const doneBalance = data.receivable.doneCents - data.payable.doneCents;
  const resultPositive = data.resultCents >= 0;
  return `
    <section class="kpi-grid" aria-label="Totais do período">
      <article class="kpi-card kpi-receivable">
        <div class="kpi-head">
          <span class="kpi-label">Recebimentos previstos</span>
          <span class="kpi-icon type-receivable">${icon('receivable', 18)}</span>
        </div>
        <div class="kpi-value amount-receivable">${formatBRL(data.receivable.totalCents)}</div>
        <div class="kpi-foot">Realizado: ${formatBRL(data.receivable.doneCents)} · Pendente: ${formatBRL(data.receivable.pendingCents)}</div>
      </article>

      <article class="kpi-card kpi-payable">
        <div class="kpi-head">
          <span class="kpi-label">Pagamentos previstos</span>
          <span class="kpi-icon type-payable">${icon('payable', 18)}</span>
        </div>
        <div class="kpi-value amount-payable">${formatBRL(data.payable.totalCents)}</div>
        <div class="kpi-foot">Pago: ${formatBRL(data.payable.doneCents)} · Pendente: ${formatBRL(data.payable.pendingCents)}</div>
      </article>

      <article class="kpi-card ${resultPositive ? 'kpi-positive' : 'kpi-negative'}">
        <div class="kpi-head">
          <span class="kpi-label">Saldo previsto</span>
          <span class="kpi-icon">${icon('wallet', 18)}</span>
        </div>
        <div class="kpi-value">${formatBRL(data.resultCents)}</div>
        <div class="kpi-foot">${resultPositive ? 'Recebimentos superam os pagamentos.' : 'Pagamentos superam os recebimentos.'}</div>
      </article>

      <article class="kpi-card ${doneBalance >= 0 ? 'kpi-positive' : 'kpi-negative'}">
        <div class="kpi-head">
          <span class="kpi-label">Saldo realizado</span>
          <span class="kpi-icon">${icon('checkCircle', 18)}</span>
        </div>
        <div class="kpi-value">${formatBRL(doneBalance)}</div>
        <div class="kpi-foot">${plural(Number(data.receivable.doneCount || 0) + Number(data.payable.doneCount || 0), 'compromisso realizado', 'compromissos realizados')} no período</div>
      </article>
    </section>

    <section class="report-sides">
      ${sideCard('Detalhamento dos recebimentos', data.receivable, 'receivable')}
      ${sideCard('Detalhamento dos pagamentos', data.payable, 'payable')}
    </section>

    <section class="card report-section-card">
      <div class="card-header">
        <div>
          <h3 class="card-title">Comparativo mensal</h3>
          <p class="card-subtitle">Recebimentos, pagamentos e resultado por mês dentro do período.</p>
        </div>
      </div>
      ${monthlyTable(data.monthly)}
    </section>

    <section class="card report-section-card">
      <div class="card-header">
        <div>
          <h3 class="card-title">Resumo por categoria</h3>
          <p class="card-subtitle">Distribuição dos valores previstos, realizados e pendentes.</p>
        </div>
      </div>
      ${categoryTable(data.categories)}
    </section>
  `;
}

export async function render(root, shell) {
  shell.setTitle('Relatórios', 'Analise seus números por período');

  const initial = presetRange('month');
  let startDate = initial.startDate;
  let endDate = initial.endDate;
  let activePreset = 'month';
  let report = null;
  let requestId = 0;
  let destroyed = false;

  root.innerHTML = `
    <section class="page reports-page" id="reports-page">
      <div class="page-head">
        <div>
          <h2 class="page-heading">Relatórios financeiros</h2>
          <p class="page-subheading">Acompanhe totais, pendências, atrasos e comparativos do período.</p>
        </div>
        <div class="report-actions">
          <div class="field field-inline">
            <label for="report-export-kind" class="sr-only">Conteúdo do arquivo CSV</label>
            <select id="report-export-kind">
              ${EXPORT_KINDS.map((kind) => `<option value="${kind.value}">${kind.label}</option>`).join('')}
            </select>
          </div>
          <button type="button" class="btn btn-secondary" id="report-export">${icon('download', 17)} Exportar CSV</button>
        </div>
      </div>

      <div class="card report-filter-card">
        <div class="preset-row" role="group" aria-label="Períodos rápidos">
          ${PRESETS.map((preset) => `<button type="button" class="preset-chip ${preset.key === 'month' ? 'is-active' : ''}" data-report-preset="${preset.key}">${preset.label}</button>`).join('')}
        </div>
        <div class="report-date-row">
          <div class="field">
            <label for="report-start">Início do período</label>
            <input type="date" id="report-start" value="${startDate}">
          </div>
          <div class="field">
            <label for="report-end">Fim do período</label>
            <input type="date" id="report-end" value="${endDate}">
          </div>
          <button type="button" class="btn btn-primary" id="report-apply">${icon('filter', 16)} Aplicar período</button>
        </div>
      </div>

      <div id="report-content">${loadingBlock('Calculando relatório...')}</div>
    </section>
  `;

  const page = root.querySelector('#reports-page');
  const content = page.querySelector('#report-content');
  const startInput = page.querySelector('#report-start');
  const endInput = page.querySelector('#report-end');
  const exportKind = page.querySelector('#report-export-kind');
  const exportButton = page.querySelector('#report-export');

  const updatePresetHighlight = () => {
    page.querySelectorAll('[data-report-preset]').forEach((button) => {
      button.classList.toggle('is-active', button.dataset.reportPreset === activePreset);
    });
  };

  const load = async (quiet = false) => {
    const current = ++requestId;
    if (!quiet) content.innerHTML = loadingBlock('Calculando relatório...');
    try {
      const result = await api.getReport(startDate, endDate);
      if (destroyed || current !== requestId) return;
      report = result;
      content.innerHTML = reportTemplate(result);
    } catch (error) {
      if (destroyed || current !== requestId) return;
      if (quiet && report) {
        showToast(error.message, 'error');
        return;
      }
      content.innerHTML = `
        <div class="card">
          <div class="empty-state error-state">
            <div class="empty-icon">${icon('alert', 26)}</div>
            <h3>Não foi possível gerar o relatório</h3>
            <p>${escapeHtml(error.message)}</p>
            <button type="button" class="btn btn-secondary" data-report-retry>${icon('undo', 16)} Tentar novamente</button>
          </div>
        </div>
      `;
    }
  };

  const applyRange = () => {
    const nextStart = startInput.value;
    const nextEnd = endInput.value;
    if (!nextStart || !nextEnd) {
      showToast('Informe as datas de início e fim do período.', 'error');
      return;
    }
    if (nextEnd < nextStart) {
      showToast('A data final não pode ser anterior à data inicial.', 'error');
      return;
    }
    startDate = nextStart;
    endDate = nextEnd;
    activePreset = null;
    updatePresetHighlight();
    load(false);
  };

  page.addEventListener('click', async (event) => {
    const presetButton = event.target.closest('[data-report-preset]');
    if (presetButton) {
      const key = presetButton.dataset.reportPreset;
      const range = presetRange(key);
      startDate = range.startDate;
      endDate = range.endDate;
      startInput.value = startDate;
      endInput.value = endDate;
      activePreset = key;
      updatePresetHighlight();
      load(false);
      return;
    }
    if (event.target.closest('#report-apply')) {
      applyRange();
      return;
    }
    if (event.target.closest('[data-report-retry]')) {
      load(false);
    }
  });

  [startInput, endInput].forEach((input) => {
    input.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        applyRange();
      }
    });
  });

  exportButton.addEventListener('click', async () => {
    if (!startDate || !endDate) return;
    setButtonLoading(exportButton, true, 'Exportando...');
    try {
      const path = await api.exportReport(exportKind.value, startDate, endDate);
      setButtonLoading(exportButton, false);
      if (path) {
        showToast(`Relatório CSV salvo em: ${path}`, 'success', 7000);
      } else {
        showToast('Exportação cancelada.', 'info');
      }
    } catch (error) {
      setButtonLoading(exportButton, false);
      showToast(error.message || 'Não foi possível exportar o relatório.', 'error');
    }
  });

  const handleDataChanged = () => load(true);
  window.addEventListener('meu-fluxo:data-changed', handleDataChanged);

  await load(false);

  return {
    destroy() {
      destroyed = true;
      window.removeEventListener('meu-fluxo:data-changed', handleDataChanged);
    },
  };
}
