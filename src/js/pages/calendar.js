import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import {
  WEEKDAYS,
  addMonths,
  currentMonth,
  escapeHtml,
  formatBRL,
  formatDateBR,
  monthLabel,
  pad2,
  plural,
  statusLabel,
  todayISO,
  typeLabel,
} from '../utils/format.js';
import { loadingBlock } from '../utils/dom.js';
import { openModal } from '../components/modal.js';
import { showToast } from '../components/toast.js';
import { openCommitmentDetails } from '../components/commitment-actions.js';

function chipTemplate(item) {
  const done = item.displayStatus === 'done';
  const overdue = item.displayStatus === 'overdue';
  const label = `${typeLabel(item.type)}: ${item.description} · ${formatBRL(item.amountCents)} · ${formatDateBR(item.dueDate)} · ${statusLabel(item.displayStatus)}`;
  return `
    <button type="button" class="cal-chip cal-${item.type} ${done ? 'is-done' : ''} ${overdue ? 'is-overdue' : ''}" data-calendar-id="${item.id}" title="${escapeHtml(label)}">
      <span class="cal-chip-dot"></span>
      <span class="cal-chip-text">${escapeHtml(item.description)}</span>
      <span class="cal-chip-amount">${formatBRL(item.amountCents)}</span>
    </button>
  `;
}

function buildCalendar(items, month) {
  const [year, monthNumber] = month.split('-').map(Number);
  const firstWeekday = new Date(year, monthNumber - 1, 1).getDay();
  const totalDays = new Date(year, monthNumber, 0).getDate();
  const today = todayISO();
  const byDay = new Map();
  for (const item of items) {
    const day = Number(String(item.dueDate).slice(8, 10));
    if (!byDay.has(day)) byDay.set(day, []);
    byDay.get(day).push(item);
  }

  const cells = [];
  for (let i = 0; i < firstWeekday; i += 1) {
    cells.push('<div class="calendar-day is-empty" aria-hidden="true"></div>');
  }
  for (let day = 1; day <= totalDays; day += 1) {
    const iso = `${month}-${pad2(day)}`;
    const dayItems = (byDay.get(day) || []).slice().sort((a, b) => a.id - b.id);
    const visible = dayItems.slice(0, 3);
    const hiddenCount = dayItems.length - visible.length;
    const classes = ['calendar-day'];
    if (iso === today) classes.push('is-today');
    if (dayItems.some((item) => item.displayStatus === 'overdue')) classes.push('has-overdue');
    cells.push(`
      <div class="${classes.join(' ')}" data-day="${day}">
        <div class="calendar-day-head">
          <span class="calendar-day-number">${day}</span>
          ${iso === today ? '<span class="today-tag">Hoje</span>' : ''}
          ${dayItems.length ? `<span class="day-count">${dayItems.length}</span>` : ''}
        </div>
        <div class="calendar-day-items">
          ${visible.map(chipTemplate).join('')}
          ${hiddenCount > 0 ? `<button type="button" class="cal-more" data-cal-more="${day}">+${hiddenCount} ${hiddenCount === 1 ? 'outro' : 'outros'}</button>` : ''}
        </div>
      </div>
    `);
  }
  const trailing = (7 - ((firstWeekday + totalDays) % 7)) % 7;
  for (let i = 0; i < trailing; i += 1) {
    cells.push('<div class="calendar-day is-empty" aria-hidden="true"></div>');
  }

  return `
    <div class="calendar-grid-wrap card">
      <div class="calendar-weekdays">
        ${WEEKDAYS.map((day) => `<div class="calendar-weekday">${day}</div>`).join('')}
      </div>
      <div class="calendar-grid">${cells.join('')}</div>
    </div>
  `;
}

function summaryTemplate(items, month) {
  const receivable = items
    .filter((item) => item.type === 'receivable')
    .reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const payable = items
    .filter((item) => item.type === 'payable')
    .reduce((sum, item) => sum + Number(item.amountCents || 0), 0);
  const overdue = items.filter((item) => item.displayStatus === 'overdue').length;

  return `
    <div class="list-summary">
      <span class="list-count">${monthLabel(month)} · ${plural(items.length, 'compromisso no mês', 'compromissos no mês')}</span>
      <div class="inline-stats">
        <span class="inline-stat"><span>A receber</span><strong class="amount-receivable">${formatBRL(receivable)}</strong></span>
        <span class="inline-stat"><span>A pagar</span><strong class="amount-payable">${formatBRL(payable)}</strong></span>
        <span class="inline-stat"><span>Em atraso</span><strong>${overdue}</strong></span>
      </div>
    </div>
  `;
}

export async function render(root, shell) {
  shell.setTitle('Calendário', 'Visualize seus compromissos por dia');

  let month = currentMonth();
  let items = [];
  let requestId = 0;
  let destroyed = false;

  root.innerHTML = `<section class="page calendar-page" id="calendar-page"></section>`;
  const page = root.querySelector('#calendar-page');

  const openDayModal = (day) => {
    const dayItems = items.filter((item) => Number(String(item.dueDate).slice(8, 10)) === day);
    if (!dayItems.length) return;
    const dateLabel = formatDateBR(`${month}-${pad2(day)}`);
    openModal({
      title: `Compromissos de ${dateLabel}`,
      subtitle: `${plural(dayItems.length, 'compromisso', 'compromissos')} nesta data`,
      size: 'md',
      content: `
        <div class="day-detail-list">
          ${dayItems
            .map((item) => {
              const done = item.displayStatus === 'done';
              return `
                <button type="button" class="day-detail-item" data-open-detail="${item.id}">
                  <span class="cal-chip-dot cal-dot-${item.type}"></span>
                  <span class="day-detail-main">
                    <strong>${escapeHtml(item.description)}</strong>
                    <small>${typeLabel(item.type)}${item.categoryName ? ` · ${escapeHtml(item.categoryName)}` : ''}</small>
                  </span>
                  <span class="day-detail-side">
                    <strong class="amount-${item.type}">${formatBRL(item.amountCents)}</strong>
                    <span class="status-badge ${done ? 'status-done' : item.displayStatus === 'overdue' ? 'status-overdue' : 'status-pending'}">${statusLabel(item.displayStatus)}</span>
                  </span>
                </button>
              `;
            })
            .join('')}
        </div>
      `,
      footer: `<button type="button" class="btn btn-secondary" data-day-close>Fechar</button>`,
      onMount({ overlay, close }) {
        overlay.querySelector('[data-day-close]').addEventListener('click', close);
        overlay.querySelectorAll('[data-open-detail]').forEach((button) => {
          button.addEventListener('click', () => {
            const item = items.find((candidate) => candidate.id === Number(button.dataset.openDetail));
            close();
            if (item) {
              window.setTimeout(() => openCommitmentDetails(item, refresh), 40);
            }
          });
        });
      },
    });
  };

  const renderFrame = () => {
    page.innerHTML = `
      <div class="page-head">
        <div>
          <h2 class="page-heading">Calendário de ${monthLabel(month)}</h2>
          <p class="page-subheading">Clique em um compromisso para ver detalhes, editar ou marcar como realizado.</p>
        </div>
        <div class="month-switcher" role="group" aria-label="Navegação entre meses">
          <button type="button" class="btn-icon" data-cal-month="-1" title="Mês anterior" aria-label="Mês anterior">${icon('chevronLeft', 18)}</button>
          <button type="button" class="month-switcher-label" data-cal-today title="Voltar ao mês atual">${monthLabel(month)}</button>
          <button type="button" class="btn-icon" data-cal-month="1" title="Próximo mês" aria-label="Próximo mês">${icon('chevronRight', 18)}</button>
        </div>
      </div>
      <div class="calendar-legend" aria-label="Legenda">
        <span class="legend-item"><span class="legend-dot legend-receivable"></span> Recebimento</span>
        <span class="legend-item"><span class="legend-dot legend-payable"></span> Pagamento</span>
        <span class="legend-item"><span class="legend-dot legend-done"></span> Realizado</span>
        <span class="legend-item"><span class="legend-dot legend-overdue"></span> Em atraso</span>
        <a href="#/history" class="link-more calendar-history-link">Ver histórico ${icon('chevronRight', 14)}</a>
      </div>
      <div id="cal-content">${loadingBlock('Carregando calendário...')}</div>
    `;
  };

  const content = () => page.querySelector('#cal-content');
  const refresh = () => load(true);

  const load = async (quiet = false) => {
    const current = ++requestId;
    if (!quiet) content().innerHTML = loadingBlock('Carregando calendário...');
    try {
      const result = await api.getCalendarMonth(month);
      if (destroyed || current !== requestId) return;
      items = Array.isArray(result) ? result : [];
      content().innerHTML = `${summaryTemplate(items, month)}${buildCalendar(items, month)}`;
    } catch (error) {
      if (destroyed || current !== requestId) return;
      if (quiet) {
        showToast(error.message, 'error');
        return;
      }
      content().innerHTML = `
        <div class="empty-state error-state card">
          <div class="empty-icon">${icon('alert', 26)}</div>
          <h3>Não foi possível carregar o calendário</h3>
          <p>${escapeHtml(error.message)}</p>
          <button type="button" class="btn btn-secondary" data-cal-retry>${icon('undo', 16)} Tentar novamente</button>
        </div>
      `;
    }
  };

  page.addEventListener('click', (event) => {
    const navButton = event.target.closest('[data-cal-month]');
    if (navButton) {
      month = addMonths(month, Number(navButton.dataset.calMonth));
      renderFrame();
      load(false);
      return;
    }
    if (event.target.closest('[data-cal-today]')) {
      month = currentMonth();
      renderFrame();
      load(false);
      return;
    }
    if (event.target.closest('[data-cal-retry]')) {
      load(false);
      return;
    }
    const moreButton = event.target.closest('[data-cal-more]');
    if (moreButton) {
      openDayModal(Number(moreButton.dataset.calMore));
      return;
    }
    const chip = event.target.closest('[data-calendar-id]');
    if (chip) {
      const item = items.find((candidate) => candidate.id === Number(chip.dataset.calendarId));
      if (item) openCommitmentDetails(item, refresh);
    }
  });

  const handleDataChanged = () => load(true);
  window.addEventListener('meu-fluxo:data-changed', handleDataChanged);

  renderFrame();
  await load(false);

  return {
    destroy() {
      destroyed = true;
      window.removeEventListener('meu-fluxo:data-changed', handleDataChanged);
    },
  };
}
