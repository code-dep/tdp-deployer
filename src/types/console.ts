export interface ConsoleLogChunk {
  content: string
  offset: number
  truncated: boolean
}

export interface ConsoleLine {
  id: string
  text: string
  kind: ConsoleLineKind
}

export type ConsoleLineKind =
  | 'default'
  | 'info'
  | 'success'
  | 'warning'
  | 'error'
  | 'command'
