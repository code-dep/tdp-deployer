<script setup lang="ts">
import { onMounted } from 'vue'
import { LoaderCircle } from '@lucide/vue'
import { Toaster } from 'vue-sonner'

import AppShell from '@/layouts/AppShell.vue'
import EmptyServerState from '@/components/EmptyServerState.vue'

import { useServerStore } from '@/stores/server.store'
import { useColorMode } from '@vueuse/core'
import 'vue-sonner/style.css'
import {
  initializeServerRuntimeEvents,
} from '@/stores/server-runtime.store'

const {
  loading,
  initialized,
  error,
  hasWorkspace,
  loadServers,
  upsertServer,
} = useServerStore()

onMounted(() => {
  void initializeServerRuntimeEvents()
  void loadServers()
})

const { colorMode } = useColorMode()
</script>

<template>
  <div class="h-screen w-screen overflow-hidden">
    <div
      v-if="!initialized || loading"
      class="flex h-full w-full flex-col items-center justify-center gap-3"
    >
      <LoaderCircle class="size-7 animate-spin" />

      <p class="text-sm text-muted-foreground">
        Loading servers...
      </p>
    </div>

    <div
      v-else-if="error && !hasWorkspace"
      class="flex h-full w-full items-center justify-center p-6"
    >
      <div class="max-w-md text-center">
        <h1 class="font-semibold">
          Unable to load servers
        </h1>

        <p class="mt-2 text-sm text-destructive">
          {{ error }}
        </p>
      </div>
    </div>

    <EmptyServerState
      v-else-if="!hasWorkspace"
      @created="upsertServer"
    />

    <AppShell v-else />

    <Toaster
      position="top-right"
      rich-colors
      close-button
    />
  </div>
</template>