import { reactive } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  listen,
  type UnlistenFn,
} from '@tauri-apps/api/event'
import { toast } from 'vue-sonner'

export interface CreateServerValues {
  name: string
  licenseKey: string
  directory: string

  projectName?: string
  description?: string
  tags?: string
  locale?: string
  maxClients?: number
  steamWebApiKey?: string
}

export interface ManagedServer {
  id: string
  name: string

  rootDirectory: string
  binariesDirectory: string
  dataDirectory: string

  projectName: string
  description: string
  tags: string
  locale: string
  maxClients: number

  gamePort: number
  txAdminPort: number

  artifactUrl: string

  status: string
  processId: number | null
  lastError: string | null

  createdAt: number
}

export interface ServerInstallProgress {
  serverId: string
  stage: string
  message: string
  progress: number
}

export interface ServerInstallationState {
  id: string
  name: string

  status: string
  message: string
  progress: number

  error: string | null
  server: ManagedServer | null
}

export const serverInstallations = reactive<
  Record<string, ServerInstallationState>
>({})

let listenerPromise: Promise<UnlistenFn> | null = null

export async function initializeInstallationEvents(): Promise<void> {
  if (!listenerPromise) {
    listenerPromise = listen<ServerInstallProgress>(
      'server-install-progress',
      event => {
        const progress = event.payload
        const installation = serverInstallations[progress.serverId]

        if (!installation) {
          return
        }

        installation.status = progress.stage
        installation.message = progress.message
        installation.progress = progress.progress
      },
    )
  }

  await listenerPromise
}

export function prepareServerInstallation(
  id: string,
  name: string,
): void {
  serverInstallations[id] = {
    id,
    name,

    status: 'preparing',
    message: 'Preparing server installation...',
    progress: 0,

    error: null,
    server: null,
  }
}

export async function startServerInstallation(
  id: string,
  values: CreateServerValues,
): Promise<ManagedServer> {
  await initializeInstallationEvents()

  const installation = serverInstallations[id]

  if (!installation) {
    throw new Error('Installation state was not initialized.')
  }

  const creationPromise = invoke<ManagedServer>(
    'create_server',
    {
      request: {
        id,
        ...values,
      },
    },
  )

  toast.promise(creationPromise, {
    loading: `Creating ${values.name}...`,

    success: (server: ManagedServer) => {
      return `${server.name} has been created`
    },

    error: (error: unknown) => {
      return getErrorMessage(error)
    },
  })

  try {
    const server = await creationPromise

    installation.status = server.status
    installation.message =
      server.status === 'running'
        ? 'Server installed and running.'
        : 'Server installation completed.'

    installation.progress = 100
    installation.server = server
    installation.error = server.lastError

    return server
  } catch (error) {
    const message = getErrorMessage(error)

    installation.status = 'error'
    installation.message = 'Server installation failed.'
    installation.error = message

    throw error
  }
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message
  }

  if (typeof error === 'string') {
    return error
  }

  return 'An unexpected error occurred.'
}