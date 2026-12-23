function getInvoke() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (typeof invoke !== 'function') {
    throw new Error('Execute o Meu Fluxo pelo aplicativo desktop (Tauri) para acessar os dados locais.');
  }
  return invoke;
}

async function call(command, args = {}) {
  try {
    return await getInvoke()(command, args);
  } catch (error) {
    let message;
    if (typeof error === 'string') {
      message = error;
    } else if (error && typeof error.message === 'string') {
      message = error.message;
    } else {
      message = 'Não foi possível concluir a operação.';
    }
    throw new Error(message);
  }
}

export const api = {
  getDashboard: (month) => call('get_dashboard', { month }),
  getCalendarMonth: (month) => call('get_calendar_month', { month }),
  listTransactions: (filter) => call('list_transactions', { filter }),
  createCommitment: (input) => call('create_commitment', { input }),
  getCommitment: (transactionId) => call('get_commitment', { transactionId }),
  updateCommitment: (transactionId, scope, input) =>
    call('update_commitment', { transactionId, scope, input }),
  deleteCommitment: (transactionId, scope = 'single') =>
    call('delete_commitment', { transactionId, scope }),
  setCommitmentDone: (transactionId, done, effectiveDate = null) =>
    call('set_commitment_done', { transactionId, done, effectiveDate }),
  cancelRecurrence: (transactionId) => call('cancel_recurrence', { transactionId }),
  listCategories: (kind = null) => call('list_categories', { kind }),
  createCategory: (input) => call('create_category', { input }),
  updateCategory: (categoryId, input) => call('update_category', { categoryId, input }),
  deleteCategory: (categoryId) => call('delete_category', { categoryId }),
  getReport: (startDate, endDate) => call('get_report', { startDate, endDate }),
  exportReport: (kind, startDate, endDate) =>
    call('export_report', { kind, startDate, endDate }),
  pickFolder: () => call('pick_folder'),
  pickBackupFile: () => call('pick_backup_file'),
  createBackup: (folder) => call('create_backup', { folder }),
  listBackups: (folder) => call('list_backups', { folder }),
  restoreBackup: (path) => call('restore_backup', { path }),
  getSettings: () => call('get_settings'),
  saveSettings: (settings) => call('save_settings', { settings }),
  sendTestNotification: () => call('send_test_notification'),
  playNotificationSound: () => call('play_notification_sound'),
  listPendingReminders: () => call('list_pending_reminders'),
  acknowledgeReminder: (reminderId) => call('acknowledge_reminder', { reminderId }),
  snoozeReminder: (reminderId, minutes = 10) =>
    call('snooze_reminder', { reminderId, minutes }),
  getDataInfo: () => call('get_data_info'),
  quitApp: () => call('quit_app'),
  hideMainWindow: () => call('hide_main_window'),
};
