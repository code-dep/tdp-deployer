function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
}

const ANSI_SEQUENCE =
  /\x1b(?:\[[0-9;]*[A-Za-z]|\][^\x07]*\x07)/g

const ANSI_FRAGMENT = /(?:\d{1,3};)*\d{1,3}m/g

const CONTROL_CHARS =
  /[\x00-\x08\x0B-\x1C\x1E-\x1F\x7F]/g

const FX_LOG_LINE =
  /^\[\s*([^\]]+?)\s*\]\s*(.*)$/

export function stripAnsi(text: string): string {
  return text
    .replace(ANSI_SEQUENCE, '')
    .replace(/\[\d{1,3}(?:;\d{1,3})*(?:m)?(?=[A-Za-z])/g, '')
    .replace(ANSI_FRAGMENT, '')
    .replace(CONTROL_CHARS, '')
    .replace(/\uFFFD/g, '')
}

export function normalizeConsoleLine(text: string): string {
  return stripAnsi(text)
    .replace(/\r/g, '')
    .trimEnd()
}

export function classifyConsoleLine(text: string): string {
  const normalized = normalizeConsoleLine(text).toLowerCase()

  if (
    normalized.includes('fatal error') ||
    normalized.includes('error:') ||
    normalized.startsWith('error ') ||
    normalized.includes(' failed') ||
    normalized.includes('failed ')
  ) {
    return 'console-line-error'
  }

  if (
    normalized.includes('warn') ||
    normalized.includes('warning')
  ) {
    return 'console-line-warning'
  }

  if (
    normalized.includes('scanning resources') ||
    normalized.includes('found ') ||
    normalized.includes('started') ||
    normalized.includes('ready') ||
    normalized.includes('authenticated') ||
    normalized.includes('authenticating')
  ) {
    return 'console-line-success'
  }

  if (
    normalized.startsWith('>') ||
    normalized.includes('cmd:') ||
    normalized.includes('command')
  ) {
    return 'console-line-command'
  }

  if (
    normalized.includes('citizen-server') ||
    normalized.includes('txadmin') ||
    normalized.includes('fxserver') ||
    normalized.includes('svadhesive') ||
    normalized.includes('resources')
  ) {
    return 'console-line-info'
  }

  return 'console-line-default'
}

function splitMergedFxLines(line: string): string[] {
  const matches = [
    ...line.matchAll(/\[\s*[^\]]+\]/g),
  ]

  if (matches.length <= 1) {
    const normalized = line.trim()

    return normalized ? [normalized] : []
  }

  const lines: string[] = []

  if (matches[0].index! > 0) {
    const prefix = line
      .slice(0, matches[0].index)
      .trim()

    if (prefix) {
      lines.push(prefix)
    }
  }

  for (let index = 0; index < matches.length; index += 1) {
    const start = matches[index].index!
    const end = index + 1 < matches.length
      ? matches[index + 1].index!
      : line.length

    const segment = line.slice(start, end).trim()

    if (segment) {
      lines.push(segment)
    }
  }

  return lines
}

export function processConsoleLine(line: string): string[] {
  const normalized = normalizeConsoleLine(line)

  if (!normalized) {
    return []
  }

  return splitMergedFxLines(normalized)
}

export function splitConsoleContent(content: string): string[] {
  if (!content) {
    return []
  }

  const lines: string[] = []

  for (const rawLine of content.split('\n')) {
    lines.push(...processConsoleLine(rawLine))
  }

  return lines
}

export function highlightConsoleLine(text: string): string {
  const clean = normalizeConsoleLine(text)

  if (!clean) {
    return '<span class="console-line-default">&nbsp;</span>'
  }

  const fxMatch = clean.match(FX_LOG_LINE)

  if (fxMatch) {
    const tag = fxMatch[1].trim()
    const message = fxMatch[2]
    const messageClass = classifyConsoleLine(message)

    return [
      '<span class="console-line-tag">',
      `[${escapeHtml(tag)}]`,
      '</span>',
      ' ',
      `<span class="${messageClass}">`,
      escapeHtml(message),
      '</span>',
    ].join('')
  }

  if (clean.startsWith('> ')) {
    return `<span class="console-line-command">${escapeHtml(clean)}</span>`
  }

  return `<span class="${classifyConsoleLine(clean)}">${escapeHtml(clean)}</span>`
}
