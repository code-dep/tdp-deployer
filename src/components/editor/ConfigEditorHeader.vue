<script setup lang="ts">
import {
  RotateCcw,
  Save,
} from '@lucide/vue'

import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'

withDefaults(
  defineProps<{
    serverName: string
    hasUnsavedChanges?: boolean
    saving?: boolean
    loading?: boolean
  }>(),
  {
    hasUnsavedChanges: false,
    saving: false,
    loading: false,
  },
)

const emit = defineEmits<{
  save: []
  discard: []
  reload: []
}>()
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
          CFG Editor
        </h1>

        <Badge
          v-if="hasUnsavedChanges"
          variant="secondary"
        >
          Unsaved
        </Badge>
      </div>

      <p class="mt-1 truncate text-sm text-muted-foreground">
        Editing
        <span class="font-medium text-foreground">
          server.cfg
        </span>
        on
        {{ serverName }}
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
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
        :disabled="!hasUnsavedChanges || loading"
        @click="emit('discard')"
      >
        Discard
      </Button>

      <Button
        type="button"
        size="sm"
        :disabled="!hasUnsavedChanges || saving || loading"
        @click="emit('save')"
      >
        <Save class="size-3.5" />
        Save
      </Button>
    </div>
  </header>
</template>
