import {
    reactive,
  } from 'vue'
  
  import {
    invoke,
  } from '@tauri-apps/api/core'
  
  import {
    listen,
    type UnlistenFn,
  } from '@tauri-apps/api/event'
  
  import {
    toast,
  } from 'vue-sonner'
  
  export interface ServerRuntimeState {
    serverId: string
    status: string
    processId: number | null
    message: string | null
  }
  
  export const serverRuntimeStates = reactive<
    Record<string, ServerRuntimeState>
  >({})
  
  let listenerPromise: Promise<UnlistenFn> | null = null
  
  export async function initializeServerRuntimeEvents(): Promise<void> {
    if (!listenerPromise) {
      listenerPromise = listen<ServerRuntimeState>(
        'server-runtime-changed',
        event => {
          serverRuntimeStates[event.payload.serverId] =
            event.payload
        },
      )
    }
  
    await listenerPromise
  }
  
  export async function startServer(
    serverId: string,
  ): Promise<ServerRuntimeState> {
    return executeRuntimeCommand(
      'start_server',
      {
        serverId,
      },
      'Starting server...',
      'Server started',
    )
  }
  
  export async function stopServer(
    serverId: string,
  ): Promise<ServerRuntimeState> {
    return executeRuntimeCommand(
      'stop_server',
      {
        serverId,
      },
      'Stopping server...',
      'Server stopped',
    )
  }
  
  export async function restartServer(
    serverId: string,
  ): Promise<ServerRuntimeState> {
    return executeRuntimeCommand(
      'restart_server',
      {
        serverId,
      },
      'Restarting server...',
      'Server restarted',
    )
  }
  
  export async function announceServer(
    serverId: string,
    message: string,
  ): Promise<ServerRuntimeState> {
    return executeRuntimeCommand(
      'announce_server',
      {
        serverId,
        message,
      },
      'Sending announcement...',
      'Announcement sent',
    )
  }
  
  export async function kickPlayer(
    serverId: string,
    playerId: number,
    reason = 'Kicked by an administrator',
  ): Promise<ServerRuntimeState> {
    return executeRuntimeCommand(
      'kick_player',
      {
        serverId,
        playerId,
        reason,
      },
      `Kicking player ${playerId}...`,
      `Player ${playerId} kicked`,
    )
  }
  
  async function executeRuntimeCommand(
    command: string,
    args: Record<string, unknown>,
    loadingMessage: string,
    successMessage: string,
  ): Promise<ServerRuntimeState> {
    const promise = invoke<ServerRuntimeState>(
      command,
      args,
    )
  
    toast.promise(promise, {
      loading: loadingMessage,
  
      success: result => {
        serverRuntimeStates[result.serverId] = result
  
        return successMessage
      },
  
      error: error => getErrorMessage(error),
    })
  
    return await promise
  }
  
  function getErrorMessage(error: unknown): string {
    if (error instanceof Error) {
      return error.message
    }
  
    if (typeof error === 'string') {
      return error
    }
  
    return 'An unexpected server error occurred.'
  }