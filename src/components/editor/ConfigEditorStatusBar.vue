<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    filePath?: string
    content?: string
    hasUnsavedChanges?: boolean
    lineCount?: number
  }>(),
  {
    filePath: '',
    content: '',
    hasUnsavedChanges: false,
    lineCount: 0,
  },
)

const statusLabel = computed(() => {
  return props.hasUnsavedChanges
    ? 'Unsaved changes'
    : 'All changes saved'
})
</script>

<template>
  <footer
    class="
      flex shrink-0 flex-wrap items-center justify-between
      gap-3 border-t bg-card px-4 py-2
      text-xs text-muted-foreground
    "
  >
    <div class="flex min-w-0 items-center gap-3">
      <span
        class="size-2 rounded-full"
        :class="
          hasUnsavedChanges
            ? 'bg-amber-400'
            : 'bg-emerald-500'
        "
      />

      <span>
        {{ statusLabel }}
      </span>

      <span
        v-if="filePath"
        class="truncate font-mono"
      >
        {{ filePath }}
      </span>
    </div>

    <div class="flex items-center gap-4">
      <span>
        {{ lineCount }} lines
      </span>

      <span>
        {{ content.length }} characters
      </span>
    </div>
  </footer>
</template>
