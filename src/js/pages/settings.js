import { api } from '../services/api.js';
import { icon } from '../utils/icons.js';
import {
  escapeHtml,
  formatBytes,
  formatDateTimeBR,
  kindLabel,
} from '../utils/format.js';
import { applyTheme } from '../utils/theme.js';
import { loadingBlock, setButtonLoading } from '../utils/dom.js';
import { confirmDialog, openModal } from '../components/modal.js';
import { showToast } from '../components/toast.js';

const PALETTE = [
  '#ef4444',
  '#f97316',
  '#f59e0b',
  '#eab308',
  '#84cc16',
  '#22c55e',
  '#10b981',
  '#14b8a6',
  '#06b6d4',
  '#3b82f6',
  '#6366f1',
  '#8b5cf6',
  '#d946ef',
  '#ec4899',
  '#64748b',
];

function categoriesBodyTemplate(categories) {
  if (!categories.length) {
    return `
      <div class="mini-empty">
        ${icon('tag', 24)}
        <p>Nenhuma categoria cadastrada. Crie uma para organizar seus compromissos.</p>
      </div>
    `;
  }
  return `
    <div class="category-list">
      ${categories
        .map(
          (category) => `
            <div class="category-row">
              <span class="category-color" style="background:${escapeHtml(category.color)}"></span>
              <span class="category-name">${escapeHtml(category.name)}</span>
              <span class="kind-pill kind-${category.kind}">${kindLabel(category.kind)}</span>
              <div class="category-actions">
                <button type="button" class="btn-icon row-action" data-cat-edit="${category.id}" title="Editar categoria" aria-label="Editar categoria ${escapeHtml(category.name)}">${icon('edit', 16)}</button>
                <button type="button" class="btn-icon row-action row-action-danger" data-cat-delete="${category.id}" title="Excluir categoria" aria-label="Excluir categoria ${escapeHtml(category.name)}">${icon('trash', 16)}</button>
              </div>
            </div>
          `,
        )
        .join('')}
    </div>
    <p class="hint categories-hint">Excluir uma categoria não apaga compromissos: eles passam a ficar “Sem categoria”.</p>
  `;
}

function backupListTemplate({ loading, error, backups, folder }) {
  if (loading) return loadingBlock('Procurando backups...');
  if (error) {
    return `
      <div class="empty-state error-state compact-empty">
        <div class="empty-icon">${icon('alert', 24)}</div>
        <h3>Não foi possível listar os backups</h3>
        <p>${escapeHtml(error)}</p>
        <button type="button" class="btn btn-secondary btn-sm" data-refresh-backups>${icon('refresh', 15)} Tentar novamente</button>
      </div>
    `;
  }
  if (!folder) {
    return `<div class="mini-empty">${icon('folder', 24)}<p>Escolha uma pasta para listar os backups disponíveis.</p></div>`;
  }
  if (!backups.length) {
    return `<div class="mini-empty">${icon('archive', 24)}<p>Nenhum backup encontrado nesta pasta. Crie o primeiro backup manual ao lado.</p></div>`;
  }
  return `
    <div class="backup-list">
      ${backups
        .map(
          (backup) => `
            <div class="backup-row">
              <div class="backup-main">
                <div class="backup-name-line">
                  <span class="backup-icon">${icon('archive', 17)}</span>
                  <strong class="backup-name" title="${escapeHtml(backup.path)}">${escapeHtml(backup.fileName)}</strong>
                  ${backup.automatic ? '<span class="auto-badge">Automático</span>' : '<span class="manual-badge">Manual</span>'}
                </div>
                <div class="backup-meta">
                  <span>${icon('clock', 13)} ${formatDateTimeBR(backup.createdAt)}</span>
                  <span>${formatBytes(backup.sizeBytes)}</span>
                  <span class="mono" title="SHA-256: ${escapeHtml(backup.checksum)}">SHA-256 ${escapeHtml(String(backup.checksum).slice(0, 12))}…</span>
                </div>
              </div>
              <button type="button" class="btn btn-sm btn-secondary" data-restore-path="${escapeHtml(backup.path)}" data-restore-label="${escapeHtml(backup.fileName)}">${icon('upload', 15)} Restaurar</button>
            </div>
          `,
        )
        .join('')}
    </div>
    <p class="hint backups-hint">A restauração substitui os dados atuais. Um backup de segurança é criado automaticamente antes de restaurar.</p>
  `;
}

function generalTemplate(settings, selectedTheme) {
  return `
    <form id="settings-form" class="form" novalidate>
      <div class="settings-block">
        <h4 class="settings-block-title">${icon('sun', 16)} Aparência</h4>
        <div class="theme-options" role="radiogroup" aria-label="Tema do aplicativo">
          <label class="theme-option">
            <input type="radio" name="settings-theme" value="light" ${selectedTheme === 'light' ? 'checked' : ''}>
            <span class="theme-card">
              <span class="theme-preview theme-preview-light" aria-hidden="true">
                <span class="preview-side"></span>
                <span class="preview-main"><span class="preview-line"></span><span class="preview-line short"></span><span class="preview-block"></span></span>
              </span>
              <span class="theme-name">${icon('sun', 16)} Claro</span>
            </span>
          </label>
          <label class="theme-option">
            <input type="radio" name="settings-theme" value="dark" ${selectedTheme === 'dark' ? 'checked' : ''}>
            <span class="theme-card">
              <span class="theme-preview theme-preview-dark" aria-hidden="true">
                <span class="preview-side"></span>
                <span class="preview-main"><span class="preview-line"></span><span class="preview-line short"></span><span class="preview-block"></span></span>
              </span>
              <span class="theme-name">${icon('moon', 16)} Escuro</span>
            </span>
          </label>
        </div>
      </div>

      <div class="settings-block">
        <h4 class="settings-block-title">${icon('bell', 16)} Notificações e execução</h4>
        <label class="toggle-row">
          <span class="toggle-text">
            <strong>Lembretes de vencimento</strong>
            <small>Envia notificações nativas do sistema nos dias escolhidos em cada compromisso.</small>
          </span>
          <span class="switch">
            <input type="checkbox" id="settings-reminders" ${settings.remindersEnabled ? 'checked' : ''}>
            <span class="switch-track"></span>
          </span>
        </label>
        <label class="toggle-row">
          <span class="toggle-text">
            <strong>Som nas notificações</strong>
            <small>Reproduz um aviso sonoro suave e discreto ao exibir lembretes de vencimento.</small>
          </span>
          <span class="switch">
            <input type="checkbox" id="settings-notification-sound" ${settings.notificationSound !== false ? 'checked' : ''}>
            <span class="switch-track"></span>
          </span>
        </label>
        <label class="toggle-row">
          <span class="toggle-text">
            <strong>Confirmar lembretes com um clique</strong>
            <small>Abre uma janela de aviso que só é liberada ao clicar em “Dar ciência”. Fechar a janela adia o lembrete por 10 minutos.</small>
          </span>
          <span class="switch">
            <input type="checkbox" id="settings-reminder-acknowledgement" ${settings.reminderAcknowledgement !== false ? 'checked' : ''}>
            <span class="switch-track"></span>
          </span>
        </label>
        <label class="toggle-row">
          <span class="toggle-text">
            <strong>Continuar em segundo plano</strong>
            <small>Ao fechar a janela, o Meu Fluxo permanece na bandeja do sistema para lembrar você dos vencimentos.</small>
          </span>
          <span class="switch">
            <input type="checkbox" id="settings-background" ${settings.runInBackground ? 'checked' : ''}>
            <span class="switch-track"></span>
          </span>
        </label>
        <div class="notification-actions">
          <button type="button" class="btn btn-secondary btn-sm" data-play-notification-sound>${icon('volume', 15)} Ouvir som</button>
          <button type="button" class="btn btn-secondary btn-sm" data-test-notification>${icon('bell', 15)} Enviar notificação de teste</button>
        </div>
      </div>

      <div class="settings-block">
        <h4 class="settings-block-title">${icon('archive', 16)} Backup automático</h4>
        <label class="toggle-row">
          <span class="toggle-text">
            <strong>Backup automático diário</strong>
            <small>Uma cópia do banco é criada por dia enquanto o aplicativo estiver em execução.</small>
          </span>
          <span class="switch">
            <input type="checkbox" id="settings-auto-backup" ${settings.autoBackupEnabled ? 'checked' : ''}>
            <span class="switch-track"></span>
          </span>
        </label>
        <div class="field">
          <label for="settings-backup-folder">Pasta dos backups automáticos</label>
          <div class="input-group">
            <input type="text" id="settings-backup-folder" value="${escapeHtml(settings.backupFolder || '')}" placeholder="Escolha uma pasta..." readonly>
            <button type="button" class="btn btn-secondary" data-pick-auto-folder>${icon('folder', 16)} Escolher pasta</button>
          </div>
        </div>
        <div class="field">
          <label for="settings-backup-keep">Manter os últimos</label>
          <div class="input-suffix">
            <input type="number" id="settings-backup-keep" min="1" max="100" step="1" value="${Number(settings.backupKeep || 20)}">
            <span>arquivos de backup</span>
          </div>
          <p class="hint">Entre 1 e 100 arquivos. Os backups automáticos mais antigos são removidos.</p>
        </div>
        <p class="hint">Último backup automático: ${settings.lastAutoBackup ? escapeHtml(formatDateTimeBR(settings.lastAutoBackup)) : 'ainda não realizado'}.</p>
      </div>

      <div id="settings-error" class="form-error" role="alert" hidden></div>
      <div class="form-actions">
        <button type="submit" class="btn btn-primary" id="settings-save">${icon('save', 17)} Salvar configurações</button>
      </div>
    </form>
  `;
}

function dataInfoTemplate(info) {
  return `
    <div class="data-info-grid">
      <div class="detail-row">
        <span>Versão do aplicativo</span>
        <strong>${escapeHtml(info.version)}</strong>
      </div>
      <div class="detail-row">
        <span>Armazenamento</span>
        <strong>SQLite local · 100% offline</strong>
      </div>
      <div class="detail-row detail-row-wide">
        <span>Arquivo do banco de dados</span>
        <strong class="mono break-all">${escapeHtml(info.dbPath)}</strong>
      </div>
      <div class="detail-row detail-row-wide">
        <span>Pasta de dados</span>
        <strong class="mono break-all">${escapeHtml(info.dataDir)}</strong>
      </div>
      <div class="detail-row detail-row-wide">
        <span>Pasta padrão de backups</span>
        <strong class="mono break-all">${escapeHtml(info.backupsDir)}</strong>
      </div>
    </div>
    <div class="privacy-box">
      <span class="privacy-icon">${icon('shield', 24)}</span>
      <div>
        <strong>Seus dados são somente seus</strong>
        <p>O Meu Fluxo funciona sem internet, sem inteligência artificial, sem telemetria, sem cadastro e sem integração bancária. Todos os compromissos ficam em um banco SQLite neste computador.</p>
      </div>
    </div>
  `;
}

export async function render(root, shell) {
  shell.setTitle('Configurações', 'Personalize o aplicativo e proteja seus dados');

  let settings = null;
  let categories = [];
  let dataInfo = null;
  let selectedTheme = 'light';
  let manualFolder = '';
  let backups = [];
  let backupsLoading = false;
  let backupsError = '';
  let restoreNotice = '';
  let backupRequestId = 0;
  let destroyed = false;

  root.innerHTML = `
    <section class="page settings-page" id="settings-page">
      <div id="settings-content">${loadingBlock('Carregando configurações...')}</div>
    </section>
  `;
  const page = root.querySelector('#settings-page');
  const content = () => page.querySelector('#settings-content');

  const updateBackupList = () => {
    const listEl = page.querySelector('#backup-list');
    if (!listEl) return;
    listEl.innerHTML = backupListTemplate({
      loading: backupsLoading,
      error: backupsError,
      backups,
      folder: manualFolder,
    });
  };

  const refreshBackups = async () => {
    const input = page.querySelector('#manual-backup-folder');
    if (input) manualFolder = input.value.trim();
    const current = ++backupRequestId;
    backupsLoading = true;
    backupsError = '';
    updateBackupList();
    try {
      const result = manualFolder ? await api.listBackups(manualFolder) : [];
      if (destroyed || current !== backupRequestId) return;
      backups = Array.isArray(result) ? result : [];
      backupsLoading = false;
      updateBackupList();
    } catch (error) {
      if (destroyed || current !== backupRequestId) return;
      backupsLoading = false;
      backupsError = error.message || 'Não foi possível ler a pasta de backups.';
      updateBackupList();
    }
  };

  const renderCategoriesBody = () => {
    const body = page.querySelector('#categories-body');
    if (body) body.innerHTML = categoriesBodyTemplate(categories);
  };

  const reloadCategories = async () => {
    try {
      categories = await api.listCategories();
      renderCategoriesBody();
    } catch (error) {
      showToast(error.message || 'Não foi possível carregar as categorias.', 'error');
    }
  };

  const renderContent = () => {
    content().innerHTML = `
      <div class="page-head">
        <div>
          <h2 class="page-heading">Configurações</h2>
          <p class="page-subheading">Aparência, notificações, categorias, backups e informações dos seus dados locais.</p>
        </div>
      </div>

      <div class="settings-grid">
        <section class="card settings-card" id="general-card">
          <div class="card-header">
            <div>
              <h3 class="card-title">Preferências do aplicativo</h3>
              <p class="card-subtitle">Escolha como o Meu Fluxo aparece e se comporta.</p>
            </div>
          </div>
          ${generalTemplate(settings, selectedTheme)}
        </section>

        <section class="card settings-card" id="categories-card">
          <div class="card-header">
            <div>
              <h3 class="card-title">Categorias</h3>
              <p class="card-subtitle">Organize recebimentos e pagamentos por assunto.</p>
            </div>
            <button type="button" class="btn btn-sm btn-secondary" data-cat-new>${icon('plus', 16)} Nova categoria</button>
          </div>
          <div id="categories-body">${categoriesBodyTemplate(categories)}</div>
        </section>

        <section class="card settings-card settings-wide" id="backup-card">
          <div class="card-header">
            <div>
              <h3 class="card-title">Backup e restauração</h3>
              <p class="card-subtitle">Crie cópias de segurança completas do seu banco de dados e restaure quando precisar.</p>
            </div>
            <button type="button" class="btn btn-sm btn-secondary" data-restore-file>${icon('upload', 16)} Restaurar de arquivo...</button>
          </div>
          <div id="restore-notice">${restoreNotice}</div>
          <div class="backup-grid">
            <div class="backup-create">
              <h4 class="settings-block-title">Backup manual</h4>
              <div class="field">
                <label for="manual-backup-folder">Pasta de destino</label>
                <div class="input-group">
                  <input type="text" id="manual-backup-folder" value="${escapeHtml(manualFolder)}" placeholder="Escolha uma pasta...">
                  <button type="button" class="btn btn-secondary" data-pick-manual-folder>${icon('folder', 16)} Escolher pasta</button>
                </div>
                <p class="hint">O arquivo .sqlite é gravado com verificação de integridade e acompanhado por um manifesto .json com SHA-256.</p>
              </div>
              <button type="button" class="btn btn-primary" data-create-backup>${icon('save', 16)} Criar backup agora</button>
            </div>
            <div class="backup-list-wrap">
              <div class="backup-list-head">
                <h4 class="settings-block-title">Backups nesta pasta</h4>
                <button type="button" class="btn btn-sm btn-ghost" data-refresh-backups>${icon('refresh', 15)} Atualizar lista</button>
              </div>
              <div id="backup-list">${backupListTemplate({ loading: backupsLoading, error: backupsError, backups, folder: manualFolder })}</div>
            </div>
          </div>
        </section>

        <section class="card settings-card settings-wide" id="data-card">
          <div class="card-header">
            <div>
              <h3 class="card-title">Dados e privacidade</h3>
              <p class="card-subtitle">Onde suas informações ficam armazenadas neste computador.</p>
            </div>
          </div>
          ${dataInfoTemplate(dataInfo)}
        </section>
      </div>
    `;
  };

  const loadAll = async (showLoading = true) => {
    if (showLoading) content().innerHTML = loadingBlock('Carregando configurações...');
    try {
      const [loadedSettings, loadedCategories, loadedInfo] = await Promise.all([
        api.getSettings(),
        api.listCategories(),
        api.getDataInfo(),
      ]);
      if (destroyed) return;
      settings = loadedSettings;
      categories = loadedCategories;
      dataInfo = loadedInfo;
      selectedTheme = settings.theme === 'dark' ? 'dark' : 'light';
      applyTheme(selectedTheme);
      manualFolder = settings.backupFolder || dataInfo.backupsDir || '';
      renderContent();
      await refreshBackups();
    } catch (error) {
      if (destroyed) return;
      content().innerHTML = `
        <div class="card">
          <div class="empty-state error-state">
            <div class="empty-icon">${icon('alert', 26)}</div>
            <h3>Não foi possível carregar as configurações</h3>
            <p>${escapeHtml(error.message)}</p>
            <button type="button" class="btn btn-secondary" data-settings-retry>${icon('undo', 16)} Tentar novamente</button>
          </div>
        </div>
      `;
    }
  };

  const openCategoryModal = (category = null) => {
    const isEdit = Boolean(category);
    let color = category?.color && /^#[0-9a-fA-F]{6}$/.test(category.color) ? category.color : '#3b82f6';
    const kind = category?.kind || 'payable';
    const kindOptions = [
      ['payable', 'Pagamentos'],
      ['receivable', 'Recebimentos'],
      ['both', 'Ambos'],
    ]
      .map(
        ([value, label]) =>
          `<option value="${value}" ${kind === value ? 'selected' : ''}>${label}</option>`,
      )
      .join('');

    openModal({
      title: isEdit ? 'Editar categoria' : 'Nova categoria',
      subtitle: isEdit ? category.name : 'Crie uma categoria para classificar seus compromissos.',
      size: 'sm',
      content: `
        <form id="category-form" class="form" novalidate>
          <div id="cat-error" class="form-error" role="alert" hidden></div>
          <div class="field">
            <label for="cat-name">Nome <span class="req">*</span></label>
            <input type="text" id="cat-name" maxlength="60" autocomplete="off" placeholder="Ex.: Moradia, Alimentação..." value="${escapeHtml(category?.name || '')}" data-autofocus>
          </div>
          <div class="field">
            <label for="cat-kind">Tipo</label>
            <select id="cat-kind">${kindOptions}</select>
          </div>
          <div class="field">
            <label for="cat-color">Cor</label>
            <div class="color-picker-row">
              <input type="color" id="cat-color" value="${escapeHtml(color)}" aria-label="Selecionar cor personalizada">
              <div class="color-swatches">
                ${PALETTE.map(
                  (swatch) =>
                    `<button type="button" class="color-swatch ${swatch === color.toLowerCase() ? 'is-active' : ''}" data-color-swatch="${swatch}" style="background:${swatch}" aria-label="Usar cor ${swatch}"></button>`,
                ).join('')}
              </div>
            </div>
          </div>
        </form>
      `,
      footer: `
        <button type="button" class="btn btn-secondary" data-cat-cancel>Cancelar</button>
        <button type="submit" form="category-form" class="btn btn-primary" id="cat-submit">${isEdit ? 'Salvar alterações' : 'Criar categoria'}</button>
      `,
      onMount({ overlay, close }) {
        const form = overlay.querySelector('#category-form');
        const nameInput = overlay.querySelector('#cat-name');
        const kindSelect = overlay.querySelector('#cat-kind');
        const colorInput = overlay.querySelector('#cat-color');
        const errorBox = overlay.querySelector('#cat-error');
        const submitButton = overlay.querySelector('#cat-submit');
        const swatches = [...overlay.querySelectorAll('[data-color-swatch]')];

        overlay.querySelector('[data-cat-cancel]').addEventListener('click', close);

        const syncSwatches = () => {
          const value = colorInput.value.toLowerCase();
          swatches.forEach((swatch) => {
            swatch.classList.toggle('is-active', swatch.dataset.colorSwatch === value);
          });
        };
        colorInput.addEventListener('input', syncSwatches);
        swatches.forEach((swatch) => {
          swatch.addEventListener('click', () => {
            colorInput.value = swatch.dataset.colorSwatch;
            syncSwatches();
          });
        });

        const showError = (message) => {
          errorBox.textContent = message;
          errorBox.hidden = false;
        };

        form.addEventListener('submit', async (event) => {
          event.preventDefault();
          errorBox.hidden = true;
          const name = nameInput.value.trim();
          if (!name) {
            showError('Informe o nome da categoria.');
            nameInput.focus();
            return;
          }
          const input = {
            name,
            kind: kindSelect.value,
            color: colorInput.value.toLowerCase(),
          };
          submitButton.disabled = true;
          submitButton.classList.add('is-loading');
          try {
            if (isEdit) await api.updateCategory(category.id, input);
            else await api.createCategory(input);
            close();
            showToast(isEdit ? 'Categoria atualizada.' : 'Categoria criada.');
            await reloadCategories();
          } catch (error) {
            submitButton.disabled = false;
            submitButton.classList.remove('is-loading');
            showError(error.message || 'Não foi possível salvar a categoria.');
          }
        });
      },
    });
  };

  const confirmRestore = async (path, label) => {
    const confirmed = await confirmDialog({
      title: 'Restaurar backup?',
      message: 'Todos os dados atuais serão substituídos pelo conteúdo do backup selecionado. Um backup de segurança será criado automaticamente antes da restauração.',
      details: `
        <div class="summary-line"><span>Arquivo</span><strong class="mono break-all">${escapeHtml(label)}</strong></div>
      `,
      confirmLabel: 'Restaurar backup',
      cancelLabel: 'Cancelar',
      danger: true,
    });
    if (!confirmed) return;
    showToast('Restaurando backup...', 'info', 2400);
    try {
      const result = await api.restoreBackup(path);
      restoreNotice = `
        <div class="callout callout-success">
          <span class="callout-icon">${icon('checkCircle', 20)}</span>
          <div class="callout-content">
            <strong>Backup restaurado com sucesso</strong>
            <span>Os dados foram substituídos. Um backup de segurança do estado anterior foi salvo em <span class="mono break-all">${escapeHtml(result.safetyBackupPath)}</span>.</span>
          </div>
        </div>
      `;
      await loadAll(false);
      window.dispatchEvent(new CustomEvent('meu-fluxo:data-changed'));
      showToast('Backup restaurado com sucesso.');
    } catch (error) {
      showToast(error.message || 'Não foi possível restaurar o backup.', 'error');
    }
  };

  page.addEventListener('submit', async (event) => {
    if (event.target.id !== 'settings-form') return;
    event.preventDefault();
    const errorBox = page.querySelector('#settings-error');
    errorBox.hidden = true;
    errorBox.textContent = '';

    const remindersEnabled = page.querySelector('#settings-reminders').checked;
    const notificationSound = page.querySelector('#settings-notification-sound').checked;
    const reminderAcknowledgement = page.querySelector('#settings-reminder-acknowledgement').checked;
    const runInBackground = page.querySelector('#settings-background').checked;
    const autoBackupEnabled = page.querySelector('#settings-auto-backup').checked;
    const backupFolder = page.querySelector('#settings-backup-folder').value.trim();
    const backupKeepRaw = page.querySelector('#settings-backup-keep').value.trim();
    const backupKeep = Number.parseInt(backupKeepRaw, 10);
    const theme = page.querySelector('input[name="settings-theme"]:checked')?.value || selectedTheme;

    const showError = (message, focusEl = null) => {
      errorBox.textContent = message;
      errorBox.hidden = false;
      errorBox.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
      if (focusEl) focusEl.focus();
    };

    if (!Number.isInteger(backupKeep) || backupKeep < 1 || backupKeep > 100) {
      showError('A retenção de backups deve ser um número entre 1 e 100.', page.querySelector('#settings-backup-keep'));
      return;
    }
    if (autoBackupEnabled && !backupFolder) {
      showError('Escolha uma pasta de destino para ativar o backup automático.', page.querySelector('[data-pick-auto-folder]'));
      return;
    }

    const saveButton = page.querySelector('#settings-save');
    setButtonLoading(saveButton, true, 'Salvando...');
    try {
      const saved = await api.saveSettings({
        theme,
        remindersEnabled,
        notificationSound,
        reminderAcknowledgement,
        runInBackground,
        autoBackupEnabled,
        backupFolder,
        backupKeep,
        lastAutoBackup: settings?.lastAutoBackup || '',
      });
      settings = saved;
      selectedTheme = saved.theme === 'dark' ? 'dark' : 'light';
      applyTheme(selectedTheme);
      showToast('Configurações salvas com sucesso.');
    } catch (error) {
      showError(error.message || 'Não foi possível salvar as configurações.');
    } finally {
      setButtonLoading(saveButton, false);
    }
  });

  page.addEventListener('change', (event) => {
    const target = event.target;
    if (target.name === 'settings-theme') {
      selectedTheme = target.value === 'dark' ? 'dark' : 'light';
      applyTheme(selectedTheme);
      return;
    }
    if (target.id === 'manual-backup-folder') {
      manualFolder = target.value.trim();
      refreshBackups();
    }
  });

  page.addEventListener('click', async (event) => {
    const target = event.target;

    if (target.closest('[data-settings-retry]')) {
      await loadAll(true);
      return;
    }

    if (target.closest('[data-cat-new]')) {
      openCategoryModal(null);
      return;
    }
    const editButton = target.closest('[data-cat-edit]');
    if (editButton) {
      const category = categories.find((item) => item.id === Number(editButton.dataset.catEdit));
      if (category) openCategoryModal(category);
      return;
    }
    const deleteButton = target.closest('[data-cat-delete]');
    if (deleteButton) {
      const category = categories.find((item) => item.id === Number(deleteButton.dataset.catDelete));
      if (!category) return;
      const confirmed = await confirmDialog({
        title: 'Excluir categoria?',
        message: `A categoria "${category.name}" será excluída. Os compromissos vinculados ficarão sem categoria; nenhum lançamento será apagado.`,
        confirmLabel: 'Excluir categoria',
        danger: true,
      });
      if (!confirmed) return;
      try {
        await api.deleteCategory(category.id);
        showToast('Categoria excluída.');
        await reloadCategories();
      } catch (error) {
        showToast(error.message || 'Não foi possível excluir a categoria.', 'error');
      }
      return;
    }

    if (target.closest('[data-play-notification-sound]')) {
      const button = target.closest('[data-play-notification-sound]');
      setButtonLoading(button, true, 'Tocando...');
      try {
        await api.playNotificationSound();
      } catch (error) {
        showToast(error.message || 'Não foi possível reproduzir o som.', 'error');
      } finally {
        setButtonLoading(button, false);
      }
      return;
    }

    if (target.closest('[data-test-notification]')) {
      const button = target.closest('[data-test-notification]');
      setButtonLoading(button, true, 'Enviando...');
      try {
        await api.sendTestNotification();
        showToast('Notificação de teste enviada.');
      } catch (error) {
        showToast(error.message || 'Não foi possível enviar a notificação de teste.', 'error');
      } finally {
        setButtonLoading(button, false);
      }
      return;
    }

    if (target.closest('[data-pick-auto-folder]')) {
      const button = target.closest('[data-pick-auto-folder]');
      setButtonLoading(button, true, 'Abrindo...');
      try {
        const folder = await api.pickFolder();
        if (folder) {
          const input = page.querySelector('#settings-backup-folder');
          if (input) input.value = folder;
        }
      } catch (error) {
        showToast(error.message || 'Não foi possível selecionar a pasta.', 'error');
      } finally {
        setButtonLoading(button, false);
      }
      return;
    }

    if (target.closest('[data-pick-manual-folder]')) {
      const button = target.closest('[data-pick-manual-folder]');
      setButtonLoading(button, true, 'Abrindo...');
      try {
        const folder = await api.pickFolder();
        if (folder) {
          manualFolder = folder;
          const input = page.querySelector('#manual-backup-folder');
          if (input) input.value = folder;
          await refreshBackups();
        }
      } catch (error) {
        showToast(error.message || 'Não foi possível selecionar a pasta.', 'error');
      } finally {
        setButtonLoading(button, false);
      }
      return;
    }

    if (target.closest('[data-create-backup]')) {
      const button = target.closest('[data-create-backup]');
      const input = page.querySelector('#manual-backup-folder');
      const folder = (input?.value || '').trim();
      if (!folder) {
        showToast('Escolha uma pasta de destino para o backup.', 'error');
        input?.focus();
        return;
      }
      manualFolder = folder;
      setButtonLoading(button, true, 'Criando backup...');
      try {
        const result = await api.createBackup(folder);
        showToast(`Backup criado: ${result.path}`, 'success', 6000);
        await refreshBackups();
      } catch (error) {
        showToast(error.message || 'Não foi possível criar o backup.', 'error');
      } finally {
        setButtonLoading(button, false);
      }
      return;
    }

    if (target.closest('[data-refresh-backups]')) {
      await refreshBackups();
      return;
    }

    if (target.closest('[data-restore-file]')) {
      const button = target.closest('[data-restore-file]');
      setButtonLoading(button, true, 'Abrindo...');
      try {
        const path = await api.pickBackupFile();
        setButtonLoading(button, false);
        if (path) {
          const label = path.split(/[\\/]/).pop() || path;
          await confirmRestore(path, label);
        }
      } catch (error) {
        setButtonLoading(button, false);
        showToast(error.message || 'Não foi possível abrir o seletor de arquivos.', 'error');
      }
      return;
    }

    const restoreButton = target.closest('[data-restore-path]');
    if (restoreButton) {
      await confirmRestore(
        restoreButton.dataset.restorePath,
        restoreButton.dataset.restoreLabel || restoreButton.dataset.restorePath,
      );
    }
  });

  await loadAll(true);

  return {
    destroy() {
      destroyed = true;
    },
  };
}
