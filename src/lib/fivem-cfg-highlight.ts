function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
}

const KEYWORDS = new Set([
  'on',
  'off',
  'true',
  'false',
])

function highlightArguments(line: string, startIndex: number): string {
  let result = ''
  let index = startIndex

  while (index < line.length) {
    const character = line[index]

    if (character === '"') {
      let end = index + 1

      while (end < line.length && line[end] !== '"') {
        end += 1
      }

      if (end < line.length) {
        end += 1
      }

      result += `<span class="cfg-string">${escapeHtml(line.slice(index, end))}</span>`
      index = end
      continue
    }

    if (character === '#') {
      result += `<span class="cfg-comment">${escapeHtml(line.slice(index))}</span>`
      break
    }

    if (/\d/.test(character)) {
      let end = index

      while (end < line.length && /[\d.]/.test(line[end])) {
        end += 1
      }

      result += `<span class="cfg-number">${escapeHtml(line.slice(index, end))}</span>`
      index = end
      continue
    }

    if (/[a-zA-Z_]/.test(character)) {
      let end = index

      while (end < line.length && /[a-zA-Z0-9_-]/.test(line[end])) {
        end += 1
      }

      const word = line.slice(index, end)
      const className = KEYWORDS.has(word.toLowerCase())
        ? 'cfg-keyword'
        : 'cfg-argument'

      result += `<span class="${className}">${escapeHtml(word)}</span>`
      index = end
      continue
    }

    result += escapeHtml(character)
    index += 1
  }

  return result
}

function highlightLine(line: string): string {
  const trimmed = line.trimStart()

  if (trimmed.startsWith('#')) {
    return `<span class="cfg-comment">${escapeHtml(line)}</span>`
  }

  let index = 0
  let result = ''

  while (index < line.length && /\s/.test(line[index])) {
    result += escapeHtml(line[index])
    index += 1
  }

  const commandStart = index

  while (
    index < line.length &&
    !/\s/.test(line[index]) &&
    line[index] !== '"'
  ) {
    index += 1
  }

  if (index > commandStart) {
    result += `<span class="cfg-command">${escapeHtml(line.slice(commandStart, index))}</span>`
  }

  result += highlightArguments(line, index)

  return result || '&nbsp;'
}

export function highlightFivemCfg(content: string): string {
  if (!content) {
    return '&nbsp;'
  }

  return content
    .split('\n')
    .map(line => highlightLine(line))
    .join('\n')
}
