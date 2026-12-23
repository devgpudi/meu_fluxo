import { api } from './services/api.js';
import { icon } from './utils/icons.js';
import { escapeHtml, formatBRL, formatDateBR, typeLabel } from './utils/format.js';
import { applyTheme, getTheme } from './utils/theme.js';

applyTheme(getTheme());

api
  .getSettings()
  .then((settings) => {
    if (settings?.theme) applyTheme(settings.theme);
  })
  .catch(() => {
    /* mantém o tema local */
  });

const root = document.getElementById('ack-root');

let items = [];
let loading = true;
let errorMessage = '';

function whenLabel(daysBefore) {
  if (daysBefore === 0) return 'Vence hoje';
  if (daysBefore === 1) return 'Vence amanhã';
  return `Vence em ${daysBefore} dias`;
}

function render() {
  if (loading) {
    root.innerHTML = '<div class="ack-state"><span class="spinner"></span><span>Carregando...</span></div>';
    return;
  }

  if (!items.length) {
    root.innerHTML = `
      <div class="ack-state">
        ${icon('checkCircle', 24)}
        <span>Nenhum lembrete pendente de confirmação.</span>
      </div>
    `;
    return;
  }

  root.innerHTML = `
    <header class="ack-head">
      <span class="ack-head-icon">${icon('bell', 24)}</span>
      <div>
        <h1>Confirmação de vencimento</h1>
        <p>${items.length === 1 ? 'Um lembrete aguarda sua ciência.' : `${items.length} lembretes aguardam sua ciência.`}</p>
      </div>
    </header>

    ${errorMessage ? `<div class="ack-error" role="alert">${escapeHtml(errorMessage)}</div>` : ''}

    <div class="ack-list">
      ${items
        .map(
          (item) => `
            <article class="ack-card">
              <div class="ack-card-head">
                <span class="type-pill type-pill-${item.type}">${escapeHtml(typeLabel(item.type))}</span>
                <span class="ack-due">${icon('calendar', 14)} ${escapeHtml(whenLabel(item.daysBefore))} · ${formatDateBR(item.dueDate)}</span>
              </div>
              <h2 class="ack-title">${escapeHtml(item.description)}</h2>
              <strong class="ack-amount ${item.type === 'receivable' ? 'amount-receivable' : 'amount-payable'}">${formatBRL(item.amountCents)}</strong>
              <div class="ack-actions">
                <button type="button" class="btn btn-primary btn-sm" data-ack="${item.id}">${icon('check', 15)} Dar ciência</button>
                <button type="button" class="btn btn-secondary btn-sm" data-snooze="${item.id}">${icon('clock', 15)} Adiar 10 min</button>
              </div>
            </article>
          `,
        )
        .join('')}
    </div>

    <p class="ack-footnote">${icon('info', 14)} Fechar a janela não confirma a ciência: os lembretes pendentes retornam em 10 minutos.</p>
  `;
}

async function load() {
  try {
    items = await api.listPendingReminders();
    errorMessage = '';
  } catch (error) {
    errorMessage = error.message || 'Não foi possível carregar os lembretes pendentes.';
  } finally {
    loading = false;
    render();
  }
}

root.addEventListener('click', async (event) => {
  const ackButton = event.target.closest('[data-ack]');
  if (ackButton) {
    ackButton.disabled = true;
    try {
      await api.acknowledgeReminder(Number(ackButton.dataset.ack));
      await load();
    } catch (error) {
      ackButton.disabled = false;
      errorMessage = error.message || 'Não foi possível registrar a ciência.';
      render();
    }
    return;
  }

  const snoozeButton = event.target.closest('[data-snooze]');
  if (snoozeButton) {
    snoozeButton.disabled = true;
    try {
      await api.snoozeReminder(Number(snoozeButton.dataset.snooze), 10);
      await load();
    } catch (error) {
      snoozeButton.disabled = false;
      errorMessage = error.message || 'Não foi possível adiar o lembrete.';
      render();
    }
  }
});

if (window.__TAURI__?.event?.listen) {
  window.__TAURI__.event.listen('meu-fluxo:ack-updated', () => {
    load();
  });
}

load();
