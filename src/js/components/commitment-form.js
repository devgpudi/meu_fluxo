import { api } from '../services/api.js';
import { openModal } from './modal.js';
import { icon } from '../utils/icons.js';
import {
  escapeHtml,
  formatCentsInput,
  formatBRL,
  maskCurrencyInput,
  parseCurrencyInput,
  todayISO,
} from '../utils/format.js';

const REMINDER_OPTIONS = [
  { value: 0, label: 'No dia' },
  { value: 1, label: '1 dia antes' },
  { value: 3, label: '3 dias antes' },
  { value: 5, label: '5 dias antes' },
  { value: 7, label: '7 dias antes' },
];

function acceptsKind(category, type) {
  return category.kind === 'both' || category.kind === type;
}

function categoryOptions(categories, type, selectedId) {
  const compatible = categories.filter((category) => acceptsKind(category, type));
  const stillValid = compatible.some((category) => category.id === selectedId);
  const selected = stillValid ? selectedId : null;
  return [
    '<option value="">Sem categoria</option>',
    ...compatible.map(
      (category) =>
        `<option value="${category.id}" ${category.id === selected ? 'selected' : ''}>${escapeHtml(category.name)}</option>`,
    ),
  ].join('');
}

export async function openCommitmentForm({
  type = 'payable',
  transaction = null,
  defaultDate = null,
  onSaved,
}) {
  const isEdit = Boolean(transaction);
  const isRecurring = Boolean(transaction?.isRecurring);
  let categories = [];
  try {
    categories = await api.listCategories();
  } catch (error) {
    const { showToast } = await import('./toast.js');
    showToast(error.message, 'error');
    return;
  }

  let currentType = transaction?.type || type;
  let selectedCategoryId = transaction?.categoryId ?? null;

  const initialFrequency = isRecurring
    ? transaction?.recurrenceFrequency || 'monthly'
    : 'none';
  const initialEndDate = transaction?.recurrenceEndDate || '';
  const initialDays = new Set(transaction?.reminderDays || []);
  const remindersEnabled = Boolean(transaction?.reminderEnabled);
  const dueDate = transaction?.dueDate || defaultDate || todayISO();
  const amountValue = transaction ? formatCentsInput(transaction.amountCents) : '';

  const recurrenceSection = isEdit && !isRecurring
    ? ''
    : `
      <div class="recurrence-section" id="cf-recurrence-section">
        <div class="form-grid">
          <div class="field">
            <label for="cf-recurrence">Recorrência</label>
            <select id="cf-recurrence">
              ${isEdit ? '' : '<option value="none">Não repetir (compromisso único)</option>'}
              <option value="monthly">Mensal</option>
              <option value="yearly">Anual</option>
            </select>
          </div>
          <div class="field" id="cf-end-date-field" hidden>
            <label for="cf-recurrence-end">Repetir até (opcional)</label>
            <input type="date" id="cf-recurrence-end" value="${escapeHtml(initialEndDate)}">
            <p class="hint">Deixe em branco para continuar indefinidamente.</p>
          </div>
        </div>
        <p class="hint recurrence-hint" id="cf-recurrence-hint"></p>
      </div>
    `;

  const scopeSection = isEdit && isRecurring
    ? `
      <div class="scope-box">
        <div class="scope-heading">${icon('repeat', 16)} <span>Este compromisso faz parte de uma recorrência</span></div>
        <div class="scope-options">
          <label class="radio-card">
            <input type="radio" name="cf-scope" value="single" checked>
            <span><strong>Somente esta ocorrência</strong><small>Altera apenas este compromisso.</small></span>
          </label>
          <label class="radio-card">
            <input type="radio" name="cf-scope" value="series">
            <span><strong>Toda a série</strong><small>Altera as ocorrências pendentes da recorrência. Realizados são preservados.</small></span>
          </label>
        </div>
      </div>
    `
    : '';

  const content = `
    <form id="commitment-form" class="form" novalidate>
      <div id="cf-error" class="form-error" role="alert" hidden></div>

      <div class="field">
        <label>Tipo do compromisso</label>
        <div class="segmented" role="radiogroup" aria-label="Tipo do compromisso">
          <label class="segmented-option">
            <input type="radio" name="cf-type" value="receivable" ${currentType === 'receivable' ? 'checked' : ''}>
            <span>${icon('receivable', 17)} Recebimento</span>
          </label>
          <label class="segmented-option">
            <input type="radio" name="cf-type" value="payable" ${currentType === 'payable' ? 'checked' : ''}>
            <span>${icon('payable', 17)} Pagamento</span>
          </label>
        </div>
      </div>

      <div class="form-grid">
        <div class="field field-full">
          <label for="cf-description">Descrição <span class="req">*</span></label>
          <input type="text" id="cf-description" maxlength="160" autocomplete="off"
            placeholder="Ex.: Salário, Aluguel, Conta de energia..."
            value="${escapeHtml(transaction?.description || '')}" data-autofocus>
        </div>
        <div class="field">
          <label for="cf-amount">Valor (R$) <span class="req">*</span></label>
          <input type="text" id="cf-amount" inputmode="numeric" autocomplete="off"
            placeholder="0,00" value="${escapeHtml(amountValue)}">
        </div>
        <div class="field">
          <label for="cf-category">Categoria</label>
          <select id="cf-category">${categoryOptions(categories, currentType, selectedCategoryId)}</select>
        </div>
        <div class="field">
          <label for="cf-due-date">Data do compromisso <span class="req">*</span></label>
          <input type="date" id="cf-due-date" value="${escapeHtml(dueDate)}">
        </div>
      </div>

      ${scopeSection}
      ${recurrenceSection}

      <div class="field reminder-field">
        <label class="check-row">
          <input type="checkbox" id="cf-reminders-enabled" ${remindersEnabled ? 'checked' : ''}>
          <span>${icon('bell', 16)} Ativar lembretes locais</span>
        </label>
        <div class="reminder-options" id="cf-reminder-days">
          ${REMINDER_OPTIONS.map(
            (option) => `
              <label class="check-pill">
                <input type="checkbox" name="cf-reminder-day" value="${option.value}"
                  ${initialDays.has(option.value) ? 'checked' : ''}>
                <span>${option.label}</span>
              </label>
            `,
          ).join('')}
        </div>
        <p class="hint">Os avisos são exibidos pelo sistema operacional, mesmo com a janela fechada, enquanto o Meu Fluxo estiver em execução.</p>
      </div>

      <div class="field">
        <label for="cf-notes">Observações</label>
        <textarea id="cf-notes" rows="3" maxlength="2000" placeholder="Informações adicionais (opcional)">${escapeHtml(transaction?.notes || '')}</textarea>
      </div>
    </form>
  `;

  const footer = `
    <button type="button" class="btn btn-secondary" data-form-cancel>Cancelar</button>
    <button type="submit" form="commitment-form" class="btn btn-primary" id="cf-submit">
      ${isEdit ? 'Salvar alterações' : 'Salvar compromisso'}
    </button>
  `;

  openModal({
    title: isEdit ? 'Editar compromisso' : 'Novo compromisso',
    subtitle: isEdit
      ? `${formatBRL(transaction.amountCents)} · ${transaction.description}`
      : 'Registre um valor a receber ou uma conta a pagar.',
    size: 'lg',
    content,
    footer,
    onMount({ overlay, close }) {
      const form = overlay.querySelector('#commitment-form');
      const errorBox = overlay.querySelector('#cf-error');
      const descriptionInput = overlay.querySelector('#cf-description');
      const amountInput = overlay.querySelector('#cf-amount');
      const categorySelect = overlay.querySelector('#cf-category');
      const dueDateInput = overlay.querySelector('#cf-due-date');
      const notesInput = overlay.querySelector('#cf-notes');
      const recurrenceSelect = overlay.querySelector('#cf-recurrence');
      const endDateField = overlay.querySelector('#cf-end-date-field');
      const endDateInput = overlay.querySelector('#cf-recurrence-end');
      const recurrenceHint = overlay.querySelector('#cf-recurrence-hint');
      const remindersEnabledInput = overlay.querySelector('#cf-reminders-enabled');
      const reminderDayInputs = [...overlay.querySelectorAll('input[name="cf-reminder-day"]')];
      const reminderDaysBox = overlay.querySelector('#cf-reminder-days');
      const submitButton = overlay.querySelector('#cf-submit');
      const cancelButton = overlay.querySelector('[data-form-cancel]');

      const showError = (message, focusElement = null) => {
        errorBox.textContent = message;
        errorBox.hidden = false;
        errorBox.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        if (focusElement) focusElement.focus();
      };
      const clearError = () => {
        errorBox.hidden = true;
        errorBox.textContent = '';
      };

      if (recurrenceSelect) recurrenceSelect.value = initialFrequency;
      if (amountInput) {
        amountInput.addEventListener('input', () => maskCurrencyInput(amountInput));
      }

      const currentScope = () =>
        overlay.querySelector('input[name="cf-scope"]:checked')?.value || 'single';

      const syncReminderState = (autoSelect) => {
        const enabled = remindersEnabledInput.checked;
        reminderDaysBox.classList.toggle('disabled', !enabled);
        reminderDayInputs.forEach((input) => {
          input.disabled = !enabled;
        });
        if (enabled && autoSelect && !reminderDayInputs.some((input) => input.checked)) {
          const todayOption = reminderDayInputs.find((input) => input.value === '0');
          if (todayOption) todayOption.checked = true;
        }
      };

      const syncRecurrenceState = () => {
        if (!recurrenceSelect) return;
        const scope = currentScope();
        const singleOccurrence = isEdit && isRecurring && scope === 'single';
        const active = recurrenceSelect.value !== 'none';
        recurrenceSelect.disabled = singleOccurrence;
        if (endDateInput) endDateInput.disabled = singleOccurrence;
        if (endDateField) endDateField.hidden = !active;
        if (recurrenceHint) {
          if (singleOccurrence) {
            recurrenceHint.textContent = 'A regra de recorrência não é alterada ao editar somente esta ocorrência.';
          } else if (isRecurring) {
            recurrenceHint.textContent = 'Alterações em toda a série são aplicadas às ocorrências pendentes. Realizados e exceções são preservados.';
          } else if (active) {
            const horizon = recurrenceSelect.value === 'yearly'
              ? '10 anos'
              : '24 meses';
            recurrenceHint.textContent = `As ocorrências futuras serão geradas automaticamente para os próximos ${horizon}. Ocorrências passadas poderão aparecer como atrasadas.`;
          } else {
            recurrenceHint.textContent = '';
          }
        }
      };

      overlay.querySelectorAll('input[name="cf-type"]').forEach((radio) => {
        radio.addEventListener('change', () => {
          if (!radio.checked) return;
          currentType = radio.value;
          selectedCategoryId = categorySelect.value ? Number(categorySelect.value) : null;
          categorySelect.innerHTML = categoryOptions(categories, currentType, selectedCategoryId);
        });
      });

      overlay.querySelectorAll('input[name="cf-scope"]').forEach((radio) => {
        radio.addEventListener('change', syncRecurrenceState);
      });
      if (recurrenceSelect) recurrenceSelect.addEventListener('change', syncRecurrenceState);
      remindersEnabledInput.addEventListener('change', () => syncReminderState(true));
      cancelButton.addEventListener('click', close);

      syncReminderState(false);
      syncRecurrenceState();

      form.addEventListener('submit', async (event) => {
        event.preventDefault();
        clearError();

        const description = descriptionInput.value.trim();
        if (!description) {
          showError('Informe uma descrição para o compromisso.', descriptionInput);
          return;
        }
        const amountCents = parseCurrencyInput(amountInput.value);
        if (!amountCents || amountCents <= 0) {
          showError('Informe um valor maior que zero.', amountInput);
          return;
        }
        if (!dueDateInput.value) {
          showError('Informe a data do compromisso.', dueDateInput);
          return;
        }
        const selectedDays = reminderDayInputs
          .filter((input) => input.checked)
          .map((input) => Number(input.value))
          .sort((a, b) => a - b);
        if (remindersEnabledInput.checked && selectedDays.length === 0) {
          showError('Selecione ao menos uma opção de lembrete ou desative os lembretes.');
          return;
        }

        let recurrence = null;
        const scope = currentScope();
        const recurrenceActive = recurrenceSelect && recurrenceSelect.value !== 'none';
        if (recurrenceActive && !(isEdit && isRecurring && scope === 'single')) {
          const endDate = endDateInput?.value || null;
          if (endDate && endDate < dueDateInput.value) {
            showError('A data final da recorrência não pode ser anterior à data do compromisso.', endDateInput);
            return;
          }
          recurrence = {
            frequency: recurrenceSelect.value,
            endDate,
          };
        }

        const input = {
          type: currentType,
          description,
          amountCents,
          categoryId: categorySelect.value ? Number(categorySelect.value) : null,
          dueDate: dueDateInput.value,
          notes: notesInput.value.trim(),
          recurrence,
          remindersEnabled: remindersEnabledInput.checked,
          reminderDays: remindersEnabledInput.checked ? selectedDays : [],
        };

        submitButton.disabled = true;
        submitButton.classList.add('is-loading');
        try {
          if (isEdit) {
            await api.updateCommitment(transaction.id, scope, input);
          } else {
            await api.createCommitment(input);
          }
          close();
          const { showToast } = await import('./toast.js');
          if (!isEdit) {
            showToast('Compromisso criado com sucesso.');
          } else if (isRecurring && scope === 'series') {
            showToast('Série atualizada com sucesso.');
          } else {
            showToast('Compromisso atualizado com sucesso.');
          }
          if (typeof onSaved === 'function') await onSaved();
        } catch (error) {
          submitButton.disabled = false;
          submitButton.classList.remove('is-loading');
          showError(error.message || 'Não foi possível salvar o compromisso.');
        }
      });
    },
  });
}
