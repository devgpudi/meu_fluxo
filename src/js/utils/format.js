const MONTHS = [
  'Janeiro',
  'Fevereiro',
  'Março',
  'Abril',
  'Maio',
  'Junho',
  'Julho',
  'Agosto',
  'Setembro',
  'Outubro',
  'Novembro',
  'Dezembro',
];

const MONTHS_SHORT = [
  'jan',
  'fev',
  'mar',
  'abr',
  'mai',
  'jun',
  'jul',
  'ago',
  'set',
  'out',
  'nov',
  'dez',
];

export const WEEKDAYS = ['Dom', 'Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb'];

export function pad2(value) {
  return String(value).padStart(2, '0');
}

export function todayISO() {
  const now = new Date();
  return `${now.getFullYear()}-${pad2(now.getMonth() + 1)}-${pad2(now.getDate())}`;
}

export function currentMonth() {
  const now = new Date();
  return `${now.getFullYear()}-${pad2(now.getMonth() + 1)}`;
}

export function parseISODate(iso) {
  if (!iso) return null;
  const parts = String(iso).slice(0, 10).split('-').map(Number);
  if (parts.length !== 3 || parts.some(Number.isNaN)) return null;
  return new Date(parts[0], parts[1] - 1, parts[2]);
}

export function toISODate(date) {
  return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`;
}

export function formatDateBR(iso) {
  if (!iso) return '—';
  const date = parseISODate(iso);
  if (!date) return '—';
  return `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()}`;
}

export function formatDateTimeBR(value) {
  if (!value) return '—';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return String(value);
  return `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()} às ${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

export function monthLabel(month, short = false) {
  if (!month) return '';
  const [year, number] = month.split('-').map(Number);
  if (!year || !number || number < 1 || number > 12) return month;
  return short ? `${MONTHS_SHORT[number - 1]}/${year}` : `${MONTHS[number - 1]} de ${year}`;
}

export function monthShortLabel(month) {
  return monthLabel(month, true);
}

export function addMonths(month, delta) {
  const [year, number] = month.split('-').map(Number);
  const date = new Date(year, number - 1 + delta, 1);
  return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}`;
}

export function monthBounds(month) {
  const [year, number] = month.split('-').map(Number);
  const last = new Date(year, number, 0).getDate();
  return {
    startDate: `${year}-${pad2(number)}-01`,
    endDate: `${year}-${pad2(number)}-${pad2(last)}`,
  };
}

export function daysInMonth(month) {
  const [year, number] = month.split('-').map(Number);
  return new Date(year, number, 0).getDate();
}

export function groupThousands(digits) {
  let result = '';
  let count = 0;
  for (let index = digits.length - 1; index >= 0; index -= 1) {
    result = digits[index] + result;
    count += 1;
    if (count % 3 === 0 && index > 0) result = `.${result}`;
  }
  return result;
}

export function formatBRL(cents) {
  const value = Math.round(Number(cents) || 0);
  const negative = value < 0;
  const absolute = Math.abs(value);
  const reais = Math.floor(absolute / 100);
  const centavos = absolute % 100;
  return `${negative ? '-R$ ' : 'R$ '}${groupThousands(String(reais))},${pad2(centavos)}`;
}

export function formatCentsInput(cents) {
  const value = Math.round(Number(cents) || 0);
  const absolute = Math.max(0, Math.abs(value));
  const reais = Math.floor(absolute / 100);
  const centavos = absolute % 100;
  return `${groupThousands(String(reais))},${pad2(centavos)}`;
}

export function parseCurrencyInput(value) {
  const digits = String(value ?? '').replace(/\D/g, '');
  if (!digits) return 0;
  return Number.parseInt(digits, 10);
}

export function maskCurrencyInput(input) {
  const digits = input.value.replace(/\D/g, '').slice(0, 13);
  if (!digits) {
    input.value = '';
    return;
  }
  input.value = formatCentsInput(Number.parseInt(digits, 10));
}

export function formatBytes(bytes) {
  const value = Number(bytes) || 0;
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1).replace('.', ',')} KB`;
  return `${(value / (1024 * 1024)).toFixed(1).replace('.', ',')} MB`;
}

export function escapeHtml(value) {
  return String(value ?? '')
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

export function typeLabel(type) {
  return type === 'receivable' ? 'Recebimento' : 'Pagamento';
}

export function statusLabel(status) {
  if (status === 'done') return 'Realizado';
  if (status === 'overdue') return 'Atrasado';
  return 'Pendente';
}

export function kindLabel(kind) {
  if (kind === 'receivable') return 'Recebimentos';
  if (kind === 'payable') return 'Pagamentos';
  return 'Ambos';
}

export function recurrenceLabel(frequency) {
  if (frequency === 'monthly') return 'Mensal';
  if (frequency === 'yearly') return 'Anual';
  return 'Única';
}

export function reminderText(days) {
  const labels = {
    0: 'No dia',
    1: '1 dia antes',
    3: '3 dias antes',
    5: '5 dias antes',
    7: '7 dias antes',
  };
  return days.map((day) => labels[day] || `${day} dias antes`).join(', ');
}

export function plural(count, singular, pluralForm) {
  return `${count} ${count === 1 ? singular : pluralForm}`;
}

export function debounce(callback, delay = 250) {
  let timer = null;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => callback(...args), delay);
  };
}

export function formatPercent(part, total) {
  if (!total) return '0%';
  return `${Math.round((part / total) * 100)}%`;
}

export function previousMonth(month) {
  return addMonths(month, -1);
}

export function nextMonth(month) {
  return addMonths(month, 1);
}
