<script setup lang="ts">
import { ExternalLink } from '@lucide/vue'

import { Button } from '@/components/ui/button'

withDefaults(
  defineProps<{
    name: string
    description?: string
    canJoin?: boolean
  }>(),
  {
    description: 'FiveM server deployment',
    canJoin: true,
  },
)

const emit = defineEmits<{
  join: []
}>()
</script>

<template>
  <header
    class="
      flex min-h-18 items-center justify-between
      gap-4 border-b px-6 py-4
    "
  >
    <div class="min-w-0">
      <h1 class="truncate text-lg font-semibold">
        {{ name }}
      </h1>

      <p class="mt-1 truncate text-sm text-muted-foreground">
        {{ description }}
      </p>
    </div>

    <Button
      type="button"
      :disabled="!canJoin"
      @click="emit('join')"
    >
      <ExternalLink class="size-4" />
      Join Server
    </Button>
  </header>
</template>