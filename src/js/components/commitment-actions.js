import { api } from '../services/api.js';
import { openCommitmentForm } from './commitment-form.js';
import { confirmDialog, openModal } from './modal.js';
import { showToast } from './toast.js';
import { icon } from '../utils/icons.js';
import {
  escapeHtml,
  formatBRL,
  formatDateBR,
  recurrenceLabel,
  reminderText,
  statusLabel,
  todayISO,
  typeLabel,
} from '../utils/format.js';

function actionButton(action, id, iconName, label, className = '') {
  return `<button type="button" class="btn-icon row-action ${className}" data-action="${action}" data-id="${id}" title="${escapeHtml(label)}" aria-label="${escapeHtml(label)}">${icon(iconName, 17)}</button>`;
}

export function commitmentRow(item, { compact = false } = {}) {
  const done = item.displayStatus === 'done';
  const overdue = item.displayStatus === 'overdue';
  const statusClass =
    item.displayStatus === 'done'
      ? 'status-done'
      : overdue
        ? 'status-overdue'
        : 'status-pending';
  const recurringBadge = item.isRecurring
    ? `<span class="recurrence-tag" title="Recorrência ${recurrenceLabel(item.recurrenceFrequency).toLowerCase()}">${icon('repeat', 13)} ${escapeHtml(recurrenceLabel(item.recurrenceFrequency))}${item.isException ? ' · exceção' : ''}</span>`
    : '';
  const reminderBadge = item.reminderEnabled
    ? `<span class="reminder-tag" title="Lembretes ativados">${icon('bell', 13)}</span>`
    : '';
  const category = item.categoryName
    ? `<span class="meta-item"><span class="category-dot" style="background:${escapeHtml(item.categoryColor || '#94a3b8')}"></span>${escapeHtml(item.categoryName)}</span>`
    : '<span class="meta-item muted">Sem categoria</span>';
  const effective =
    done && item.effectiveDate && item.effectiveDate !== item.dueDate
      ? `<span class="meta-item">Realizado em ${formatDateBR(item.effectiveDate)}</span>`
      : '';

  return `
    <article class="commitment-row ${compact ? 'compact' : ''} ${statusClass}" data-row-id="${item.id}">
      <div class="commitment-type-icon type-${item.type}" aria-hidden="true">${icon(item.type === 'receivable' ? 'receivable' : 'payable', 18)}</div>
      <div class="commitment-main">
        <div class="commitment-title-line">
          <span class="commitment-title">${escapeHtml(item.description)}</span>
          ${item.isRecurring ? recurringBadge : ''}
          ${reminderBadge}
        </div>
        <div class="commitment-meta">
          <span class="meta-item">${icon('calendar', 13)} ${formatDateBR(item.dueDate)}</span>
          ${category}
          ${effective}
          ${item.notes ? `<span class="meta-item muted" title="${escapeHtml(item.notes)}">${icon('notes', 13)} Observação</span>` : ''}
        </div>
      </div>
      <div class="commitment-side">
        <div class="commitment-amount type-${item.type}">${item.type === 'receivable' ? '+' : '−'} ${formatBRL(item.amountCents)}</div>
        <span class="status-badge ${statusClass}">${statusLabel(item.displayStatus)}</span>
      </div>
      <div class="commitment-actions">
        ${
          done
            ? actionButton('undo', item.id, 'undo', 'Desfazer realização')
            : actionButton('done', item.id, 'check', item.type === 'receivable' ? 'Marcar como recebido' : 'Marcar como pago', 'row-action-done')
        }
        ${item.isRecurring ? actionButton('cancel-recurrence', item.id, 'repeatOff', 'Cancelar recorrência') : ''}
        ${actionButton('edit', item.id, 'edit', 'Editar compromisso')}
        ${actionButton('delete', item.id, 'trash', 'Excluir compromisso', 'row-action-danger')}
      </div>
    </article>
  `;
}

async function markDone(item, onDone) {
  const isReceivable = item.type === 'receivable';
  const title = isReceivable ? 'Marcar como recebido' : 'Marcar como pago';
  const confirmLabel = isReceivable ? 'Confirmar recebimento' : 'Confirmar pagamento';

  openModal({
    title,
    subtitle: item.description,
    size: 'sm',
    content: `
      <div class="mark-done-summary">
        <div class="summary-line"><span>Compromisso</span><strong>${escapeHtml(item.description)}</strong></div>
        <div class="summary-line"><span>Tipo</span><strong>${typeLabel(item.type)}</strong></div>
        <div class="summary-line"><span>Valor</span><strong class="amount-${item.type}">${formatBRL(item.amountCents)}</strong></div>
        <div class="summary-line"><span>Vencimento</span><strong>${formatDateBR(item.dueDate)}</strong></div>
      </div>
      <div class="field">
        <label for="mark-done-date">Data em que foi ${isReceivable ? 'recebido' : 'pago'} <span class="req">*</span></label>
        <input type="date" id="mark-done-date" value="${todayISO()}" data-autofocus>
        <p class="hint">Informe a data real da ${isReceivable ? 'entrada' : 'saída'} do dinheiro. Ela será usada no histórico e nos relatórios.</p>
      </div>
      <div id="mark-done-error" class="form-error" role="alert" hidden></div>
    `,
    footer: `
      <button type="button" class="btn btn-secondary" data-mark-cancel>Cancelar</button>
      <button type="button" class="btn btn-success" data-mark-confirm>${icon('check', 17)} ${confirmLabel}</button>
    `,
    onMount({ overlay, close }) {
      const dateInput = overlay.querySelector('#mark-done-date');
      const errorBox = overlay.querySelector('#mark-done-error');
      const confirmButton = overlay.querySelector('[data-mark-confirm]');
      const cancelButton = overlay.querySelector('[data-mark-cancel]');

      cancelButton.addEventListener('click', close);
      const submit = async () => {
        errorBox.hidden = true;
        if (!dateInput.value) {
          errorBox.textContent = 'Informe a data da realização.';
          errorBox.hidden = false;
          dateInput.focus();
          return;
        }
        confirmButton.disabled = true;
        confirmButton.classList.add('is-loading');
        try {
          await api.setCommitmentDone(item.id, true, dateInput.value);
          close();
          showToast(
            isReceivable
              ? 'Recebimento marcado como recebido.'
              : 'Pagamento marcado como pago.',
          );
          if (typeof onDone === 'function') await onDone();
        } catch (error) {
          confirmButton.disabled = false;
          confirmButton.classList.remove('is-loading');
          errorBox.textContent = error.message || 'Não foi possível concluir a ação.';
          errorBox.hidden = false;
        }
      };
      confirmButton.addEventListener('click', submit);
      dateInput.addEventListener('keydown', (event) => {
        if (event.key === 'Enter') {
          event.preventDefault();
          submit();
        }
      });
    },
  });
}

async function deleteRecurring(item, onDone) {
  openModal({
    title: 'Excluir compromisso recorrente',
    subtitle: `${item.description} · ${formatBRL(item.amountCents)}`,
    size: 'sm',
    content: `
      <p class="confirm-message">Escolha como deseja excluir este compromisso:</p>
      <div class="scope-options delete-scope-options">
        <label class="radio-card">
          <input type="radio" name="delete-scope" value="single" checked>
          <span><strong>Somente esta ocorrência</strong><small>Exclui apenas o compromisso de ${formatDateBR(item.dueDate)}.</small></span>
        </label>
        <label class="radio-card">
          <input type="radio" name="delete-scope" value="series">
          <span><strong>Toda a série</strong><small>Exclui as ocorrências pendentes. Compromissos já realizados são preservados no histórico.</small></span>
        </label>
      </div>
      <div id="delete-error" class="form-error" role="alert" hidden></div>
    `,
    footer: `
      <button type="button" class="btn btn-secondary" data-delete-cancel>Cancelar</button>
      <button type="button" class="btn btn-danger" data-delete-confirm>${icon('trash', 17)} Excluir</button>
    `,
    onMount({ overlay, close }) {
      const errorBox = overlay.querySelector('#delete-error');
      const confirmButton = overlay.querySelector('[data-delete-confirm]');
      overlay.querySelector('[data-delete-cancel]').addEventListener('click', close);
      confirmButton.addEventListener('click', async () => {
        const scope = overlay.querySelector('input[name="delete-scope"]:checked')?.value || 'single';
        errorBox.hidden = true;
        confirmButton.disabled = true;
        confirmButton.classList.add('is-loading');
        try {
          await api.deleteCommitment(item.id, scope);
          close();
          showToast(
            scope === 'series'
              ? 'Série excluída. Compromissos realizados foram preservados.'
              : 'Compromisso excluído.',
          );
          if (typeof onDone === 'function') await onDone();
        } catch (error) {
          confirmButton.disabled = false;
          confirmButton.classList.remove('is-loading');
          errorBox.textContent = error.message || 'Não foi possível excluir o compromisso.';
          errorBox.hidden = false;
        }
      });
    },
  });
}

async function deleteSingle(item, onDone) {
  const details = `
    <div class="summary-line"><span>Compromisso</span><strong>${escapeHtml(item.description)}</strong></div>
    <div class="summary-line"><span>Valor</span><strong>${formatBRL(item.amountCents)}</strong></div>
    <div class="summary-line"><span>Vencimento</span><strong>${formatDateBR(item.dueDate)}</strong></div>
  `;
  const confirmed = await confirmDialog({
    title: 'Excluir compromisso?',
    message: 'O compromisso será removido das listas e dos relatórios. Esta ação não pode ser desfeita.',
    details,
    confirmLabel: 'Excluir compromisso',
    danger: true,
  });
  if (!confirmed) return;
  try {
    await api.deleteCommitment(item.id, 'single');
    showToast('Compromisso excluído.');
    if (typeof onDone === 'function') await onDone();
  } catch (error) {
    showToast(error.message || 'Não foi possível excluir o compromisso.', 'error');
  }
}

async function cancelRecurrence(item, onDone) {
  const confirmed = await confirmDialog({
    title: 'Cancelar recorrência?',
    message: 'As ocorrências futuras pendentes serão removidas. Compromissos já realizados e o histórico serão preservados.',
    details: `
      <div class="summary-line"><span>Compromisso</span><strong>${escapeHtml(item.description)}</strong></div>
      <div class="summary-line"><span>Recorrência</span><strong>${recurrenceLabel(item.recurrenceFrequency)}</strong></div>
      <div class="summary-line"><span>Valor</span><strong>${formatBRL(item.amountCents)}</strong></div>
    `,
    confirmLabel: 'Cancelar recorrência',
    cancelLabel: 'Manter recorrência',
    danger: true,
  });
  if (!confirmed) return;
  try {
    await api.cancelRecurrence(item.id);
    showToast('Recorrência cancelada. Ocorrências futuras pendentes foram removidas.');
    if (typeof onDone === 'function') await onDone();
  } catch (error) {
    showToast(error.message || 'Não foi possível cancelar a recorrência.', 'error');
  }
}

async function undoDone(item, onDone) {
  const isReceivable = item.type === 'receivable';
  const confirmed = await confirmDialog({
    title: isReceivable ? 'Desfazer recebimento?' : 'Desfazer pagamento?',
    message: `O compromisso "${item.description}" voltará a ficar pendente e deixará de contar como realizado nos relatórios.`,
    confirmLabel: 'Desfazer realização',
  });
  if (!confirmed) return;
  try {
    await api.setCommitmentDone(item.id, false, null);
    showToast(
      isReceivable
        ? 'Recebimento reaberto como pendente.'
        : 'Pagamento reaberto como pendente.',
    );
    if (typeof onDone === 'function') await onDone();
  } catch (error) {
    showToast(error.message || 'Não foi possível desfazer a realização.', 'error');
  }
}

export function openCommitmentDetails(item, onChanged = null) {
  const done = item.displayStatus === 'done';
  const recurringLine = item.isRecurring
    ? `${recurrenceLabel(item.recurrenceFrequency)}${item.recurrenceEndDate ? ` até ${formatDateBR(item.recurrenceEndDate)}` : ' (sem data final)'}${item.isException ? ' · ocorrência ajustada individualmente' : ''}`
    : 'Compromisso único';
  const reminders = item.reminderEnabled && item.reminderDays?.length
    ? reminderText(item.reminderDays)
    : 'Desativados';
  const statusClass = done ? 'status-done' : item.displayStatus === 'overdue' ? 'status-overdue' : 'status-pending';

  const rows = [
    ['Tipo', typeLabel(item.type)],
    ['Valor', formatBRL(item.amountCents)],
    ['Vencimento', formatDateBR(item.dueDate)],
    ['Categoria', item.categoryName || 'Sem categoria'],
    ['Recorrência', recurringLine],
    ['Lembretes', reminders],
  ];
  if (item.effectiveDate) rows.push(['Realizado em', formatDateBR(item.effectiveDate)]);

  openModal({
    title: 'Detalhes do compromisso',
    subtitle: item.description,
    size: 'md',
    content: `
      <div class="detail-header">
        <div class="commitment-type-icon type-${item.type}" aria-hidden="true">${icon(item.type === 'receivable' ? 'receivable' : 'payable', 20)}</div>
        <div>
          <strong class="detail-title">${escapeHtml(item.description)}</strong>
          <span class="status-badge ${statusClass}">${statusLabel(item.displayStatus)}</span>
        </div>
      </div>
      <div class="detail-grid">
        ${rows
          .map(
            ([label, value]) => `
              <div class="detail-row">
                <span>${escapeHtml(label)}</span>
                <strong>${escapeHtml(value)}</strong>
              </div>
            `,
          )
          .join('')}
      </div>
      ${
        item.notes
          ? `<div class="detail-notes"><span>Observações</span><p>${escapeHtml(item.notes)}</p></div>`
          : ''
      }
    `,
    footer: `
      <button type="button" class="btn btn-ghost detail-delete" data-detail-delete>${icon('trash', 16)} Excluir</button>
      <button type="button" class="btn btn-secondary" data-detail-close>Fechar</button>
      <button type="button" class="btn btn-secondary" data-detail-edit>${icon('edit', 16)} Editar</button>
      ${
        done
          ? `<button type="button" class="btn btn-secondary" data-detail-undo>${icon('undo', 16)} Desfazer</button>`
          : `<button type="button" class="btn btn-success" data-detail-done>${icon('check', 16)} ${item.type === 'receivable' ? 'Recebido' : 'Pago'}</button>`
      }
    `,
    onMount({ overlay, close }) {
      overlay.querySelector('[data-detail-close]').addEventListener('click', close);
      overlay.querySelector('[data-detail-edit]').addEventListener('click', async () => {
        close();
        await openCommitmentForm({ type: item.type, transaction: item, onSaved: onChanged });
      });
      overlay.querySelector('[data-detail-delete]').addEventListener('click', async () => {
        close();
        if (item.isRecurring) await deleteRecurring(item, onChanged);
        else await deleteSingle(item, onChanged);
      });
      const doneButton = overlay.querySelector('[data-detail-done]');
      if (doneButton) {
        doneButton.addEventListener('click', async () => {
          close();
          await markDone(item, onChanged);
        });
      }
      const undoButton = overlay.querySelector('[data-detail-undo]');
      if (undoButton) {
        undoButton.addEventListener('click', async () => {
          close();
          await undoDone(item, onChanged);
        });
      }
    },
  });
}

export function attachCommitmentActions(container, getItems, refresh) {
  container.addEventListener('click', async (event) => {
    const button = event.target.closest('[data-action]');
    if (!button || !container.contains(button)) return;
    const id = Number(button.dataset.id);
    const item = getItems().find((candidate) => candidate.id === id);
    if (!item) return;

    const action = button.dataset.action;
    if (action === 'done') {
      await markDone(item, refresh);
    } else if (action === 'undo') {
      await undoDone(item, refresh);
    } else if (action === 'edit') {
      await openCommitmentForm({
        type: item.type,
        transaction: item,
        onSaved: refresh,
      });
    } else if (action === 'delete') {
      if (item.isRecurring) await deleteRecurring(item, refresh);
      else await deleteSingle(item, refresh);
    } else if (action === 'cancel-recurrence') {
      await cancelRecurrence(item, refresh);
    }
  });
}
