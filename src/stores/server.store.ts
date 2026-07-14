import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

import type { ManagedServer } from '@/types/server'
import { serverInstallations } from '@/stores/server-installation'

const servers = ref<ManagedServer[]>([])
const loading = ref(false)
const initialized = ref(false)
const error = ref<string | null>(null)

const hasActiveInstallation = computed(() => {
  return Object.keys(serverInstallations).length > 0
})

const hasWorkspace = computed(() => {
  return servers.value.length > 0 || hasActiveInstallation.value
})

const selectedServerId = ref('')

function selectServer(serverId: string): void {
  selectedServerId.value = serverId
}

async function loadServers(): Promise<void> {
  if (loading.value) {
    return
  }

  try {
    loading.value = true
    error.value = null

    servers.value = await invoke<ManagedServer[]>('get_servers')

    if (
      !selectedServerId.value &&
      servers.value.length > 0
    ) {
      selectedServerId.value = servers.value[0].id
    }

  } catch (cause) {
    error.value = getErrorMessage(cause)
  } finally {
    loading.value = false
    initialized.value = true
  }
}

function upsertServer(server: ManagedServer): void {
  const existingIndex = servers.value.findIndex(
    item => item.id === server.id,
  )

  if (existingIndex === -1) {
    servers.value.push(server)
    return
  }

  servers.value[existingIndex] = server
}

function removeServer(serverId: string): void {
  servers.value = servers.value.filter(
    server => server.id !== serverId,
  )
}

function getServer(serverId: string): ManagedServer | undefined {
  return servers.value.find(
    server => server.id === serverId,
  )
}

async function updateServerName(
  serverId: string,
  name: string,
): Promise<ManagedServer> {
  const server = await invoke<ManagedServer>(
    'update_server_name',
    {
      serverId,
      request: {
        name,
      },
    },
  )

  upsertServer(server)

  return server
}

async function deleteServer(
  serverId: string,
): Promise<void> {
  await invoke('delete_server', {
    serverId,
  })

  removeServer(serverId)

  if (selectedServerId.value === serverId) {
    selectedServerId.value = servers.value[0]?.id ?? ''
  }
}

function getErrorMessage(cause: unknown): string {
  if (cause instanceof Error) {
    return cause.message
  }

  if (typeof cause === 'string') {
    return cause
  }

  return 'Unable to load servers.'
}

export function useServerStore() {
  return {
    selectedServerId,
    selectServer,

    servers,
    loading,
    initialized,
    error,

    hasActiveInstallation,
    hasWorkspace,

    loadServers,
    upsertServer,
    removeServer,
    getServer,
    updateServerName,
    deleteServer,
  }
}