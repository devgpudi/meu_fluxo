import { icon } from '../utils/icons.js';
import { escapeHtml } from '../utils/format.js';

const ICONS = {
  success: 'check',
  error: 'alert',
  info: 'info',
};

export function showToast(message, type = 'success', timeout = 4200) {
  const root = document.getElementById('toast-root');
  if (!root) return;
  const element = document.createElement('div');
  element.className = `toast toast-${type}`;
  element.setAttribute('role', type === 'error' ? 'alert' : 'status');
  element.innerHTML = `
    <span class="toast-icon">${icon(ICONS[type] || 'info', 18)}</span>
    <span class="toast-message">${escapeHtml(message)}</span>
    <button type="button" class="toast-close" aria-label="Fechar aviso">${icon('x', 15)}</button>
  `;
  root.appendChild(element);
  requestAnimationFrame(() => element.classList.add('show'));

  const remove = () => {
    element.classList.remove('show');
    window.setTimeout(() => element.remove(), 200);
  };
  const timer = window.setTimeout(remove, timeout);
  element.querySelector('.toast-close').addEventListener('click', () => {
    window.clearTimeout(timer);
    remove();
  });
}
