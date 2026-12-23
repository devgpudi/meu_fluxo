import { icon } from './icons.js';
import { escapeHtml } from './format.js';

export function setHTML(element, html) {
  element.innerHTML = html;
}

export function setButtonLoading(button, loading, loadingLabel = 'Aguarde...') {
  if (!button) return;
  if (loading) {
    if (!button.dataset.originalHtml) button.dataset.originalHtml = button.innerHTML;
    button.disabled = true;
    button.classList.add('is-loading');
    button.innerHTML = `<span class="spinner spinner-sm"></span><span>${escapeHtml(loadingLabel)}</span>`;
  } else {
    button.disabled = false;
    button.classList.remove('is-loading');
    if (button.dataset.originalHtml) {
      button.innerHTML = button.dataset.originalHtml;
      delete button.dataset.originalHtml;
    }
  }
}

export function loadingBlock(message = 'Carregando...') {
  return `<div class="loading-block"><span class="spinner"></span><span>${escapeHtml(message)}</span></div>`;
}

export function emptyState(iconName, title, text, action = '') {
  return `
    <div class="empty-state">
      <div class="empty-icon">${icon(iconName, 26)}</div>
      <h3>${escapeHtml(title)}</h3>
      <p>${escapeHtml(text)}</p>
      ${action}
    </div>
  `;
}

export function errorBlock(message, retryAttribute = 'data-retry') {
  return `
    <div class="empty-state error-state">
      <div class="empty-icon">${icon('alert', 26)}</div>
      <h3>Não foi possível carregar</h3>
      <p>${escapeHtml(message)}</p>
      <button type="button" class="btn btn-secondary" ${retryAttribute}>${icon('undo', 16)} Tentar novamente</button>
    </div>
  `;
}

export function sectionTitle(title, subtitle = '') {
  return `<div class="section-heading"><div><h2>${escapeHtml(title)}</h2>${subtitle ? `<p>${escapeHtml(subtitle)}</p>` : ''}</div></div>`;
}
