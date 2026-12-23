import { icon } from '../utils/icons.js';
import { closeModal, openModal } from './modal.js';
import { openCommitmentForm } from './commitment-form.js';

export function notifyDataChanged() {
  window.dispatchEvent(new CustomEvent('meu-fluxo:data-changed'));
}

export async function openNewCommitmentFlow(defaultType = null, onSaved = null) {
  const handleSaved = async () => {
    if (typeof onSaved === 'function') await onSaved();
    else notifyDataChanged();
  };

  if (defaultType) {
    await openCommitmentForm({ type: defaultType, onSaved: handleSaved });
    return;
  }

  openModal({
    title: 'Novo compromisso',
    subtitle: 'O que você deseja registrar?',
    size: 'sm',
    content: `
      <div class="type-picker">
        <button type="button" class="type-pick type-pick-receivable" data-pick-type="receivable">
          <span class="type-pick-icon">${icon('receivable', 24)}</span>
          <span class="type-pick-text">
            <strong>Recebimento</strong>
            <small>Dinheiro que você tem a receber</small>
          </span>
          ${icon('chevronRight', 18)}
        </button>
        <button type="button" class="type-pick type-pick-payable" data-pick-type="payable">
          <span class="type-pick-icon">${icon('payable', 24)}</span>
          <span class="type-pick-text">
            <strong>Pagamento</strong>
            <small>Conta ou despesa que você precisa pagar</small>
          </span>
          ${icon('chevronRight', 18)}
        </button>
      </div>
    `,
    onMount({ overlay }) {
      overlay.querySelectorAll('[data-pick-type]').forEach((button) => {
        button.addEventListener('click', async () => {
          const type = button.dataset.pickType;
          closeModal();
          await openCommitmentForm({ type, onSaved: handleSaved });
        });
      });
    },
  });
}
