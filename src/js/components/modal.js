import { icon } from '../utils/icons.js';
import { escapeHtml } from '../utils/format.js';

let activeModal = null;

export function closeModal() {
  if (!activeModal) return;
  const current = activeModal;
  activeModal = null;
  document.removeEventListener('keydown', current.onKeyDown);
  document.body.classList.remove('modal-open');
  current.overlay.classList.remove('open');
  window.setTimeout(() => current.overlay.remove(), 140);
  if (current.previousFocus && typeof current.previousFocus.focus === 'function') {
    try {
      current.previousFocus.focus();
    } catch {
      /* ignore */
    }
  }
  if (typeof current.onClose === 'function') current.onClose();
}

export function openModal({
  title,
  subtitle = '',
  content = '',
  footer = '',
  size = 'md',
  className = '',
  onMount,
  onClose,
  dismissible = true,
}) {
  if (activeModal) closeModal();
  const root = document.getElementById('modal-root');
  const previousFocus = document.activeElement;

  const overlay = document.createElement('div');
  overlay.className = 'modal-overlay';
  overlay.innerHTML = `
    <div class="modal-panel modal-${size} ${className}" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-header">
        <div class="modal-heading">
          <h2 class="modal-title" id="modal-title">${escapeHtml(title)}</h2>
          ${subtitle ? `<p class="modal-subtitle">${escapeHtml(subtitle)}</p>` : ''}
        </div>
        <button type="button" class="btn-icon modal-close" aria-label="Fechar" data-modal-close>${icon('x', 20)}</button>
      </div>
      <div class="modal-body">${content}</div>
      ${footer ? `<div class="modal-footer">${footer}</div>` : ''}
    </div>
  `;
  root.appendChild(overlay);

  const onKeyDown = (event) => {
    if (event.key === 'Escape' && dismissible) {
      event.preventDefault();
      closeModal();
    }
    if (event.key === 'Tab') {
      const focusables = overlay.querySelectorAll(
        'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
      );
      if (!focusables.length) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }
  };

  const modal = {
    overlay,
    panel: overlay.querySelector('.modal-panel'),
    close: closeModal,
    onKeyDown,
    onClose,
    previousFocus,
  };
  activeModal = modal;

  overlay.querySelector('[data-modal-close]')?.addEventListener('click', () => {
    if (dismissible) closeModal();
  });
  overlay.addEventListener('mousedown', (event) => {
    if (event.target === overlay && dismissible) closeModal();
  });
  document.addEventListener('keydown', onKeyDown);
  document.body.classList.add('modal-open');

  requestAnimationFrame(() => overlay.classList.add('open'));

  if (typeof onMount === 'function') {
    onMount({ overlay, panel: modal.panel, close: closeModal });
  }

  window.setTimeout(() => {
    const target = overlay.querySelector('[data-autofocus]') || overlay.querySelector('.modal-body input:not([type="hidden"]), .modal-body select, .modal-body textarea, .modal-footer .btn-primary, .modal-footer .btn-danger');
    if (target && typeof target.focus === 'function') target.focus();
  }, 40);

  return modal;
}

export function confirmDialog({
  title,
  message,
  details = '',
  confirmLabel = 'Confirmar',
  cancelLabel = 'Cancelar',
  danger = false,
}) {
  return new Promise((resolve) => {
    let settled = false;
    const settle = (value) => {
      if (!settled) {
        settled = true;
        resolve(value);
      }
    };
    openModal({
      title,
      size: 'sm',
      content: `
        <div class="confirm-body">
          <div class="confirm-icon ${danger ? 'danger' : ''}">${icon(danger ? 'alert' : 'info', 24)}</div>
          <p class="confirm-message">${escapeHtml(message)}</p>
          ${details ? `<div class="confirm-details">${details}</div>` : ''}
        </div>
      `,
      footer: `
        <button type="button" class="btn btn-secondary" data-cancel>${escapeHtml(cancelLabel)}</button>
        <button type="button" class="btn ${danger ? 'btn-danger' : 'btn-primary'}" data-confirm data-autofocus>${escapeHtml(confirmLabel)}</button>
      `,
      onMount({ overlay }) {
        overlay.querySelector('[data-cancel]')?.addEventListener('click', () => {
          settle(false);
          closeModal();
        });
        overlay.querySelector('[data-confirm]')?.addEventListener('click', () => {
          settle(true);
          closeModal();
        });
      },
      onClose() {
        settle(false);
      },
    });
  });
}
