<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    lineCount?: number
    status?: string
    canSendCommands?: boolean
    paused?: boolean
  }>(),
  {
    lineCount: 0,
    status: 'offline',
    canSendCommands: false,
    paused: false,
  },
)

const inputHint = computed(() => {
  if (props.canSendCommands) {
    return 'Commands are sent directly to FXServer stdin.'
  }

  if (props.status === 'running') {
    return 'The server is running, but this app session cannot send commands. Restart the server from TDP Deployer.'
  }

  return 'Start the server from TDP Deployer to send commands.'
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
          paused
            ? 'bg-amber-400'
            : canSendCommands
              ? 'bg-emerald-500'
              : 'bg-muted-foreground'
        "
      />

      <span class="capitalize">
        {{ paused ? 'Stream paused' : status }}
      </span>

      <span class="truncate">
        {{ inputHint }}
      </span>
    </div>

    <span>
      {{ lineCount }} lines
    </span>
  </footer>
</template>
