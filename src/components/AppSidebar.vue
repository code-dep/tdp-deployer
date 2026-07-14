<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'

import {
  Sidebar,
  SidebarContent,
  SidebarHeader,
  SidebarRail,
  SidebarSeparator,
} from '@/components/ui/sidebar'

import { ScrollArea } from '@/components/ui/scroll-area'

import ServerSelector from '@/components/ServerSelector.vue'
import SidebarSearch from '@/components/sidebar/SidebarSearch.vue'
import ServerControls from '@/components/sidebar/ServerControls.vue'
import ServerInformation from '@/components/sidebar/ServerInformation.vue'
import ServerResourceUsage from '@/components/sidebar/ServerResourceUsage.vue'
import ServerSidebarNavigation from '@/components/sidebar/ServerSidebarNavigation.vue'
import {
  serverRuntimeStates,
} from '@/stores/server-runtime.store'

import { useServerStore } from '@/stores/server.store'
import { serverInstallations } from '@/stores/server-installation'
import {
  startServer,
  stopServer,
  restartServer,
} from '@/stores/server-runtime.store'

const route = useRoute()

const search = ref('')

const {
  servers,
} = useServerStore()

const selectedServerId = computed(() => {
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

const selectedServer = computed(() => {
  return servers.value.find(
    server => server.id === selectedServerId.value,
  )
})

const currentInstallation = computed(() => {
  if (!selectedServerId.value) {
    return undefined
  }

  return serverInstallations[selectedServerId.value]
})

const serverName = computed(() => {
  return (
    selectedServer.value?.name ??
    currentInstallation.value?.name ??
    'FiveM Server'
  )
})

const serverStatus = computed(() => {
  return (
    runtimeState.value?.status ??
    selectedServer.value?.status ??
    currentInstallation.value?.status ??
    'offline'
  )
})

const processStatus = computed(() => {
  return (
    runtimeState.value?.status ??
    currentInstallation.value?.status ??
    selectedServer.value?.status ??
    'offline'
  )
})

const maxPlayers = computed(() => {
  return selectedServer.value?.maxClients ?? 100
})

const mockPlayerCount = ref(50)
const mockCpuPercent = ref(21)
const mockMemoryPercent = ref(51)


type ServerAction =
  | 'start'
  | 'restart'
  | 'stop'
  | 'announce'
  | 'manage-players'

async function handleServerAction(
  action: ServerAction,
): Promise<void> {
  if (!selectedServerId.value) {
    return
  }

  switch (action) {
    case 'start':
      await startServer(selectedServerId.value)
      break

    case 'stop':
      await stopServer(selectedServerId.value)
      break

    case 'restart':
      await restartServer(selectedServerId.value)
      break

    case 'announce':
      // Nel prossimo passaggio apriremo un dialog.
      break

    case 'manage-players':
      break
  }
}

const runtimeState = computed(() => {
  if (!selectedServerId.value) {
    return undefined
  }

  return serverRuntimeStates[selectedServerId.value]
})
</script>

<template>
  <Sidebar
    collapsible="icon"
    class="overflow-hidden"
  >
    <SidebarHeader class="shrink-0 gap-2 overflow-hidden">
      <ServerSelector />

      <SidebarSearch v-model="search" />
    </SidebarHeader>

    <SidebarContent class="min-h-0 overflow-hidden p-0">
      <ScrollArea
        class="h-full w-full min-w-0"
        viewport-class="
          scroll-fade-y
          scroll-fade-t-3
          scroll-fade-b-8
          [--scroll-fade-reveal:64px]
          overflow-x-hidden
        "
      >
        <div class="min-w-0 space-y-5 px-2 pb-6">
          <ServerSidebarNavigation
            v-if="selectedServerId"
            :server-id="selectedServerId"
            :search="search"
            :player-count="mockPlayerCount"
            :max-players="maxPlayers"
          />

          <SidebarSeparator
            class="
              max-w-full
              group-data-[collapsible=icon]:hidden
            "
          />

          <ServerControls
  :server-name="serverName"
  @action="handleServerAction"
/>

          <ServerInformation
            :status="serverStatus"
            :process-status="processStatus"
            :whitelist-enabled="false"
          />

          <ServerResourceUsage
            :cpu-percent="mockCpuPercent"
            cpu-description="2.1 of 4.2 GHz"
            :memory-percent="mockMemoryPercent"
            memory-description="8.20 / 15.86 GB"
          />
        </div>
      </ScrollArea>
    </SidebarContent>

    <SidebarRail />
  </Sidebar>
</template> 