<script setup lang="ts">
import { ServerIcon } from '@lucide/vue'

import { useServerStore } from '@/stores/server.store'

const {
  servers,
  hasActiveInstallation,
} = useServerStore()
</script>

<template>
  <div class="space-y-6 p-6">
    <div>
      <h1 class="text-2xl font-semibold tracking-tight">
        Dashboard
      </h1>

      <p class="mt-1 text-sm text-muted-foreground">
        Manage your FiveM servers from one place.
      </p>
    </div>

    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <div class="rounded-xl border bg-card p-5">
        <div class="flex items-center gap-3">
          <div
            class="flex size-10 items-center justify-center rounded-lg bg-muted"
          >
            <ServerIcon class="size-5" />
          </div>

          <div>
            <p class="text-sm text-muted-foreground">
              Configured servers
            </p>

            <p class="text-2xl font-semibold">
              {{ servers.length }}
            </p>
          </div>
        </div>
      </div>

      <div class="rounded-xl border bg-card p-5">
        <p class="text-sm text-muted-foreground">
          Installation
        </p>

        <p class="mt-2 text-lg font-semibold">
          {{ hasActiveInstallation ? 'In progress' : 'Idle' }}
        </p>
      </div>
    </div>
  </div>
</template>