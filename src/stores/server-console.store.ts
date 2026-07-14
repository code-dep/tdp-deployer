import { invoke } from '@tauri-apps/api/core'
import { toast } from 'vue-sonner'

import type { ConsoleLogChunk } from '@/types/console'

export async function readServerConsoleLogs(
  serverId: string,
  offset?: number,
): Promise<ConsoleLogChunk> {
  return invoke<ConsoleLogChunk>(
    'read_server_console_logs',
    {
      serverId,
      request: {
        offset: offset ?? null,
        maxBytes: null,
      },
    },
  )
}

export async function sendServerConsoleCommand(
  serverId: string,
  command: string,
): Promise<void> {
  const promise = invoke(
    'send_server_console_command',
    {
      serverId,
      request: {
        command,
      },
    },
  )

  toast.promise(promise, {
    loading: 'Sending command...',
    success: 'Command sent',
    error: (error: unknown) => getErrorMessage(error),
  })

  await promise
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message
  }

  if (typeof error === 'string') {
    return error
  }

  return 'Unable to access the server console.'
}
