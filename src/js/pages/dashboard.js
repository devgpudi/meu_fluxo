import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import {
  addMonths,
  currentMonth,
  formatBRL,
  monthLabel,
  monthShortLabel,
} from '../utils/format.js';
import { loadingBlock } from '../utils/dom.js';
import { showToast } from '../components/toast.js';
import { attachCommitmentActions, commitmentRow } from '../components/commitment-actions.js';

function progress(part, total) {
  if (!total || total <= 0) return 0;
  return Math.min(100, Math.max(0, Math.round((part / total) * 100)));
}

function upcomingBlock(title, items, emptyText, linkHash, linkLabel) {
  return `
    <section class="card dash-list-card">
      <div class="card-header">
        <div>
          <h3 class="card-title">${title}</h3>
          <p class="card-subtitle">${items.length} ${items.length === 1 ? 'compromisso pendente' : 'compromissos pendentes'}</p>
        </div>
        <a class="link-more" href="${linkHash}">${linkLabel} ${icon('chevronRight', 14)}</a>
      </div>
      ${
        items.length
          ? `<div class="list-stack">${items.map((item) => commitmentRow(item, { compact: true })).join('')}</div>`
          : `<div class="mini-empty">${icon('checkCircle', 24)}<p>${emptyText}</p></div>`
      }
    </section>
  `;
}

function summaryTemplate(data, month) {
  const resultPositive = data.predictedResultCents >= 0;
  const receivedPct = progress(data.receivedCents, data.totalReceivableCents);
  const paidPct = progress(data.paidCents, data.totalPayableCents);
  const overdue = Number(data.overdueCount || 0);

  return `
    ${
      overdue > 0
        ? `
          <div class="callout callout-danger">
            <span class="callout-icon">${icon('alert', 20)}</span>
            <div class="callout-content">
              <strong>${overdue} ${overdue === 1 ? 'compromisso atrasado' : 'compromissos atrasados'}</strong>
              <span>Total em atraso de ${formatBRL(data.overdueTotalCents)}. Regularize ou marque como realizado quando quitar.</span>
            </div>
            <a href="#/history" class="btn btn-sm btn-secondary">Ver histórico</a>
          </div>
        `
        : ''
    }

    <section class="kpi-grid" aria-label="Indicadores do mês">
      <article class="kpi-card ${resultPositive ? 'kpi-positive' : 'kpi-negative'}">
        <div class="kpi-head">
          <span class="kpi-label">Saldo previsto do mês</span>
          <span class="kpi-icon">${icon('wallet', 18)}</span>
        </div>
        <div class="kpi-value">${formatBRL(data.predictedResultCents)}</div>
        <div class="kpi-foot">${resultPositive ? 'Recebimentos superam os pagamentos.' : 'Pagamentos superam os recebimentos.'}</div>
      </article>

      <article class="kpi-card kpi-receivable">
        <div class="kpi-head">
          <span class="kpi-label">Total a receber</span>
          <span class="kpi-icon type-receivable">${icon('receivable', 18)}</span>
        </div>
        <div class="kpi-value amount-receivable">${formatBRL(data.totalReceivableCents)}</div>
        <div class="progress" role="progressbar" aria-label="Recebimentos realizados" aria-valuenow="${receivedPct}" aria-valuemin="0" aria-valuemax="100">
          <span class="progress-bar progress-receivable" style="width:${receivedPct}%"></span>
        </div>
        <div class="kpi-foot">
          <span>${formatBRL(data.receivedCents)} já recebido</span>
          <span class="kpi-dot">·</span>
          <span>${Number(data.pendingReceivableCount || 0)} pendentes</span>
        </div>
      </article>

      <article class="kpi-card kpi-payable">
        <div class="kpi-head">
          <span class="kpi-label">Total a pagar</span>
          <span class="kpi-icon type-payable">${icon('payable', 18)}</span>
        </div>
        <div class="kpi-value amount-payable">${formatBRL(data.totalPayableCents)}</div>
        <div class="progress" role="progressbar" aria-label="Pagamentos realizados" aria-valuenow="${paidPct}" aria-valuemin="0" aria-valuemax="100">
          <span class="progress-bar progress-payable" style="width:${paidPct}%"></span>
        </div>
        <div class="kpi-foot">
          <span>${formatBRL(data.paidCents)} já pago</span>
          <span class="kpi-dot">·</span>
          <span>${Number(data.pendingPayableCount || 0)} pendentes</span>
        </div>
      </article>

      <article class="kpi-card ${overdue > 0 ? 'kpi-overdue' : 'kpi-clear'}">
        <div class="kpi-head">
          <span class="kpi-label">Em atraso</span>
          <span class="kpi-icon">${icon(overdue > 0 ? 'alert' : 'checkCircle', 18)}</span>
        </div>
        <div class="kpi-value">${formatBRL(data.overdueTotalCents)}</div>
        <div class="kpi-foot">${overdue > 0 ? `${overdue} ${overdue === 1 ? 'compromisso atrasado' : 'compromissos atrasados'}` : 'Tudo em dia com o mês.'}</div>
      </article>
    </section>

    <section class="dash-columns">
      ${upcomingBlock(
        'Próximos recebimentos',
        data.upcomingReceivables || [],
        `Nenhum recebimento pendente em ${monthShortLabel(month)}.`,
        '#/receivables',
        'Ver todos',
      )}
      ${upcomingBlock(
        'Próximos pagamentos',
        data.upcomingPayments || [],
        `Nenhum pagamento pendente em ${monthShortLabel(month)}.`,
        '#/payables',
        'Ver todos',
      )}
    </section>
  `;
}

export async function render(root, shell) {
  shell.setTitle('Dashboard', 'Visão geral das suas finanças pessoais');

  root.innerHTML = `<section class="page dashboard-page" id="dashboard-page"></section>`;
  const page = root.querySelector('#dashboard-page');

  let month = currentMonth();
  let data = null;
  let requestId = 0;
  let destroyed = false;

  const content = () => page.querySelector('#dash-content');

  const load = async (showLoading = true) => {
    const current = ++requestId;
    if (!content()) return;
    if (showLoading) content().innerHTML = loadingBlock('Carregando resumo do mês...');
    try {
      const result = await api.getDashboard(month);
      if (destroyed || current !== requestId) return;
      data = result;
      content().innerHTML = summaryTemplate(result, month);
    } catch (error) {
      if (destroyed || current !== requestId) return;
      if (showLoading) {
        content().innerHTML = `
          <div class="empty-state error-state">
            <div class="empty-icon">${icon('alert', 26)}</div>
            <h3>Não foi possível carregar o dashboard</h3>
            <p>${error.message}</p>
            <button type="button" class="btn btn-secondary" data-dash-retry>${icon('undo', 16)} Tentar novamente</button>
          </div>
        `;
      } else {
        showToast(error.message, 'error');
      }
    }
  };

  const renderFrame = () => {
    page.innerHTML = `
      <div class="page-head">
        <div>
          <h2 class="page-heading">Resumo de ${monthLabel(month)}</h2>
          <p class="page-subheading">Acompanhe o que entra, o que sai e o que ainda está pendente neste mês.</p>
        </div>
        <div class="month-switcher" role="group" aria-label="Navegação entre meses">
          <button type="button" class="btn-icon" data-dash-month="-1" title="Mês anterior" aria-label="Mês anterior">${icon('chevronLeft', 18)}</button>
          <button type="button" class="month-switcher-label" data-dash-today title="Voltar ao mês atual">${monthLabel(month)}</button>
          <button type="button" class="btn-icon" data-dash-month="1" title="Próximo mês" aria-label="Próximo mês">${icon('chevronRight', 18)}</button>
        </div>
      </div>
      <div id="dash-content">${loadingBlock('Carregando resumo do mês...')}</div>
    `;
  };

  page.addEventListener('click', (event) => {
    const navButton = event.target.closest('[data-dash-month]');
    if (navButton) {
      month = addMonths(month, Number(navButton.dataset.dashMonth));
      renderFrame();
      load(true);
      return;
    }
    if (event.target.closest('[data-dash-today]')) {
      month = currentMonth();
      renderFrame();
      load(true);
      return;
    }
    if (event.target.closest('[data-dash-retry]')) {
      renderFrame();
      load(true);
    }
  });

  const refresh = () => load(false);
  const handleDataChanged = () => load(false);
  window.addEventListener('meu-fluxo:data-changed', handleDataChanged);

  attachCommitmentActions(
    page,
    () => [...(data?.upcomingReceivables || []), ...(data?.upcomingPayments || [])],
    refresh,
  );

  renderFrame();
  await load(true);

  return {
    destroy() {
      destroyed = true;
      window.removeEventListener('meu-fluxo:data-changed', handleDataChanged);
    },
  };
}
