<script setup lang="ts">
import {
  Pause,
  Play,
  RotateCcw,
  Trash2,
} from '@lucide/vue'

import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'

withDefaults(
  defineProps<{
    serverName: string
    status?: string
    paused?: boolean
    loading?: boolean
  }>(),
  {
    status: 'offline',
    paused: false,
    loading: false,
  },
)

const emit = defineEmits<{
  clear: []
  reload: []
  togglePause: []
}>()

function statusDotClass(status: string): string {
  switch (status.toLowerCase()) {
    case 'running':
    case 'online':
      return 'bg-emerald-500'

    case 'starting':
    case 'stopping':
      return 'bg-amber-400'

    case 'error':
    case 'failed':
      return 'bg-destructive'

    default:
      return 'bg-muted-foreground'
  }
}
</script>

<template>
  <header
    class="
      flex min-h-18 shrink-0 items-center justify-between
      gap-4 border-b px-6 py-4
    "
  >
    <div class="min-w-0">
      <div class="flex items-center gap-2">
        <h1 class="truncate text-lg font-semibold">
          Live Console
        </h1>

        <Badge
          variant="secondary"
          class="capitalize"
        >
          {{ status }}
        </Badge>
      </div>

      <p class="mt-1 truncate text-sm text-muted-foreground">
        Streaming
        <span class="font-medium text-foreground">
          fxserver.log
        </span>
        from
        {{ serverName }}
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <span
        class="hidden items-center gap-2 text-xs text-muted-foreground sm:flex"
      >
        <span
          class="size-2 rounded-full"
          :class="statusDotClass(status)"
        />
        {{ paused ? 'Paused' : 'Live' }}
      </span>

      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="loading"
        @click="emit('togglePause')"
      >
        <Pause
          v-if="!paused"
          class="size-3.5"
        />

        <Play
          v-else
          class="size-3.5"
        />

        {{ paused ? 'Resume' : 'Pause' }}
      </Button>

      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="loading"
        @click="emit('reload')"
      >
        <RotateCcw class="size-3.5" />
        Reload
      </Button>

      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="loading"
        @click="emit('clear')"
      >
        <Trash2 class="size-3.5" />
        Clear
      </Button>
    </div>
  </header>
</template>
