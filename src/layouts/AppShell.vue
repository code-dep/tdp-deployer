<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import {
  PanelRightClose,
  PanelRightOpen,
} from '@lucide/vue'

import AppSidebar from '@/components/AppSidebar.vue'
import PlayersSidebar from '@/components/players/PlayersSidebar.vue'

import { Button } from '@/components/ui/button'
import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
} from '@/components/ui/sidebar'

import { useServerStore } from '@/stores/server.store'

const route = useRoute()

const playersSidebarOpen = ref(true)

const {
  servers,
  selectedServerId,
  selectServer,
} = useServerStore()

const routeServerId = computed(() => {
  const id = (
    route.params as {
      id?: string | string[]
    }
  ).id

  if (Array.isArray(id)) {
    return id[0] ?? ''
  }

  return id ?? ''
})

watch(
  routeServerId,
  id => {
    if (id) {
      selectServer(id)
    }
  },
  {
    immediate: true,
  },
)

const activeServerId = computed(() => {
  return (
    routeServerId.value ||
    selectedServerId.value ||
    servers.value[0]?.id ||
    ''
  )
})
</script>

<template>
  <SidebarProvider
    storage-key="tdp-deployer-sidebar"
    class="h-screen min-w-0 overflow-hidden"
  >
    <!-- Sidebar sinistra persistente -->
    <AppSidebar />

    <!-- Area centrale persistente -->
    <SidebarInset class="min-w-0 overflow-hidden">
      <header
        class="
          flex h-14 shrink-0 items-center
          gap-3 border-b px-4
        "
      >
        <SidebarTrigger class="-ml-1" />

        <div class="h-4 w-px bg-border" />

        <span class="text-sm font-medium">
          Server Manager
        </span>

        <div class="ml-auto">
          <Button
            v-if="activeServerId"
            type="button"
            variant="ghost"
            size="icon"
            :title="
              playersSidebarOpen
                ? 'Hide players'
                : 'Show players'
            "
            @click="playersSidebarOpen = !playersSidebarOpen"
          >
            <PanelRightClose
              v-if="playersSidebarOpen"
              class="size-4"
            />

            <PanelRightOpen
              v-else
              class="size-4"
            />

            <span class="sr-only">
              Toggle players sidebar
            </span>
          </Button>
        </div>
      </header>

      <main
        class="
          min-h-0 min-w-0 flex-1
          overflow-hidden
        "
      >
        <RouterView />
      </main>
    </SidebarInset>

    <!-- Sidebar destra persistente, fuori dal RouterView -->
    <PlayersSidebar
      v-show="playersSidebarOpen && activeServerId"
      :server-id="activeServerId"
      class="h-screen shrink-0"
    />
  </SidebarProvider>
</template>