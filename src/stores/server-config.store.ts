import { invoke } from '@tauri-apps/api/core'
import { toast } from 'vue-sonner'

import type {
  ServerConfigFile,
  ServerConfigFileContent,
} from '@/types/config'

export async function listServerConfigFiles(
  serverId: string,
): Promise<ServerConfigFile[]> {
  return invoke<ServerConfigFile[]>(
    'list_server_config_files',
    {
      serverId,
    },
  )
}

export async function readServerConfigFile(
  serverId: string,
  relativePath: string,
): Promise<ServerConfigFileContent> {
  return invoke<ServerConfigFileContent>(
    'read_server_config_file',
    {
      serverId,
      relativePath,
    },
  )
}

export async function writeServerConfigFile(
  serverId: string,
  relativePath: string,
  content: string,
): Promise<ServerConfigFileContent> {
  const promise = invoke<ServerConfigFileContent>(
    'write_server_config_file',
    {
      serverId,
      request: {
        relativePath,
        content,
      },
    },
  )

  toast.promise(promise, {
    loading: 'Saving configuration...',
    success: 'Configuration saved',
    error: (error: unknown) => getErrorMessage(error),
  })

  return promise
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message
  }

  if (typeof error === 'string') {
    return error
  }

  return 'Unable to access server configuration files.'
}
