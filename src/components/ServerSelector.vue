<script setup lang="ts">
import {
  computed,
  nextTick,
  ref,
} from 'vue'

import {
  useRoute,
  useRouter,
} from 'vue-router'

import {
  LoaderCircle,
  Plus,
  ServerIcon,
  Settings2,
} from '@lucide/vue'

import {
  Select,
  SelectContent,
  SelectItem,
  SelectSeparator,
  SelectTrigger,
} from '@/components/ui/select'

import CreateServerDialog from '@/components/CreateServerDialog.vue'
import ManageServersDialog from '@/components/ManageServersDialog.vue'

import { useServerStore } from '@/stores/server.store'
import { serverInstallations } from '@/stores/server-installation'

interface ServerOption {
  id: string
  name: string
  description: string
  status: string
  pending: boolean
}

const CREATE_SERVER_VALUE = '__create_server__'
const MANAGE_SERVERS_VALUE = '__manage_servers__'

const route = useRoute()
const router = useRouter()

const createDialogOpen = ref(false)
const manageDialogOpen = ref(false)

const {
  servers,
  upsertServer,
} = useServerStore()

const serverOptions = computed<ServerOption[]>(() => {
  const configuredServers = servers.value.map(server => ({
    id: server.id,
    name: server.name,

    description:
      server.description ||
      server.projectName ||
      'FiveM server',

    status: server.status,
    pending: false,
  }))

  const configuredServerIds = new Set(
    configuredServers.map(server => server.id),
  )

  const pendingServers = Object
    .values(serverInstallations)
    .filter(installation => {
      return !configuredServerIds.has(installation.id)
    })
    .map(installation => ({
      id: installation.id,
      name: installation.name,

      description:
        installation.message ||
        'Server installation in progress',

      status: installation.status,
      pending: true,
    }))

  return [
    ...pendingServers,
    ...configuredServers,
  ]
})

const routeServerId = computed(() => {
  const routeId = (
    route.params as {
      id?: string | string[]
    }
  ).id

  if (Array.isArray(routeId)) {
    return routeId[0] ?? ''
  }

  return routeId ?? ''
})

const selectedServerId = computed(() => {
  if (
    routeServerId.value &&
    serverOptions.value.some(
      server => server.id === routeServerId.value,
    )
  ) {
    return routeServerId.value
  }

  return serverOptions.value[0]?.id ?? ''
})

const selectedServer = computed(() => {
  return serverOptions.value.find(
    server => server.id === selectedServerId.value,
  )
})

async function handleServerChange(
  value: unknown,
): Promise<void> {
  if (typeof value !== 'string' || !value) {
    return
  }

  if (value === CREATE_SERVER_VALUE) {
    await nextTick()

    createDialogOpen.value = true
    return
  }

  if (value === MANAGE_SERVERS_VALUE) {
    await nextTick()

    manageDialogOpen.value = true
    return
  }

  if (value === routeServerId.value) {
    return
  }

  await router.push(`/servers/${value}`)
}

function statusClass(server: ServerOption): string {
  if (server.pending) {
    return 'bg-amber-500'
  }

  switch (server.status) {
    case 'running':
    case 'online':
      return 'bg-emerald-500'

    case 'error':
      return 'bg-destructive'

    default:
      return 'bg-muted-foreground'
  }
}
</script>

<template>
  <Select
    v-if="selectedServer"
    :model-value="selectedServerId"
    @update:model-value="handleServerChange"
  >
  <SelectTrigger
  size="lg"
  class="
    h-auto w-full min-w-0 max-w-full overflow-hidden
    border-0 bg-transparent p-2 text-left shadow-none
    hover:bg-sidebar-accent
    focus:ring-0 focus:ring-offset-0
    group-data-[collapsible=icon]:size-8
    group-data-[collapsible=icon]:justify-center
    group-data-[collapsible=icon]:p-0
  "
>
<div class="flex min-w-0 max-w-full flex-1 items-center gap-2 overflow-hidden">
        <div
          class="
            flex size-8 shrink-0 items-center justify-center
            rounded-lg bg-sidebar-primary
            text-sidebar-primary-foreground
          "
        >
          <LoaderCircle
            v-if="selectedServer.pending"
            class="size-4 animate-spin"
          />

          <ServerIcon
            v-else
            class="size-4"
          />
        </div>

        <div
          class="
            min-w-0 flex-1
            group-data-[collapsible=icon]:hidden
          "
        >
          <div class="flex items-center gap-2">
            <span class="truncate text-sm font-semibold">
              {{ selectedServer.name }}
            </span>

            <span
              class="size-2 shrink-0 rounded-full"
              :class="statusClass(selectedServer)"
            />
          </div>

          <span
            class="
              block truncate text-xs
              text-sidebar-foreground/60
            "
          >
            {{ selectedServer.description }}
          </span>
        </div>
      </div>
    </SelectTrigger>

    <SelectContent>
      <SelectItem
        v-for="server in serverOptions"
        :key="server.id"
        :value="server.id"
        class="py-2"
      >
        <div class="flex min-w-0 items-center gap-3 pr-4">
          <div
            class="
              flex size-8 shrink-0 items-center justify-center
              rounded-md bg-muted
            "
          >
            <LoaderCircle
              v-if="server.pending"
              class="size-4 animate-spin"
            />

            <ServerIcon
              v-else
              class="size-4"
            />
          </div>

          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="truncate font-medium">
                {{ server.name }}
              </span>

              <span
                class="size-2 shrink-0 rounded-full"
                :class="statusClass(server)"
              />
            </div>

            <span
              class="
                block max-w-64 truncate
                text-xs text-muted-foreground
              "
            >
              {{ server.description }}
            </span>
          </div>
        </div>
      </SelectItem>

      <SelectSeparator class="my-1" />

      <SelectItem
        :value="CREATE_SERVER_VALUE"
        class="py-2 text-primary focus:text-primary"
      >
        <div class="flex items-center gap-3">
          <div
            class="
              flex size-8 shrink-0 items-center justify-center
              rounded-md border border-dashed
            "
          >
            <Plus class="size-4" />
          </div>

          <div>
            <p class="font-medium">
              Create server
            </p>

            <p class="text-xs text-muted-foreground">
              Configure a new FiveM server
            </p>
          </div>
        </div>
      </SelectItem>

      <SelectItem
        :value="MANAGE_SERVERS_VALUE"
        class="py-2"
      >
        <div class="flex items-center gap-3">
          <div
            class="
              flex size-8 shrink-0 items-center justify-center
              rounded-md bg-muted
            "
          >
            <Settings2 class="size-4" />
          </div>

          <div>
            <p class="font-medium">
              Manage servers
            </p>

            <p class="text-xs text-muted-foreground">
              Rename or delete configured servers
            </p>
          </div>
        </div>
      </SelectItem>
    </SelectContent>
  </Select>

  <CreateServerDialog
    v-model:open="createDialogOpen"
    :show-trigger="false"
    @created="upsertServer"
  />

  <ManageServersDialog v-model:open="manageDialogOpen" />
</template>