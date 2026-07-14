<script setup lang="ts">
import {
  Pause,
  Play,
  Send,
} from '@lucide/vue'

import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'

const props = withDefaults(
  defineProps<{
    disabled?: boolean
    sending?: boolean
    hint?: string
  }>(),
  {
    disabled: false,
    sending: false,
    hint: 'Press Enter to send a command to FXServer.',
  },
)

const emit = defineEmits<{
  send: [command: string]
}>()

const command = defineModel<string>('command', {
  default: '',
})

function handleSubmit(): void {
  const value = command.value.trim()

  if (!value || props.sending || props.disabled) {
    return
  }

  emit('send', value)
  command.value = ''
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.key === 'Enter' && !event.shiftKey) {
    event.preventDefault()
    handleSubmit()
  }
}
</script>

<template>
  <div class="border-t bg-card px-4 py-3">
    <p
      v-if="disabled"
      class="mb-3 text-xs text-muted-foreground"
    >
      {{ hint }}
    </p>

    <div class="flex items-center gap-2">
      <span
        class="
          hidden shrink-0 font-mono text-sm
          text-muted-foreground sm:inline
        "
      >
        &gt;
      </span>

      <Input
        v-model="command"
        class="font-mono"
        :disabled="disabled || sending"
        placeholder="Enter console command..."
        @keydown="handleKeydown"
      />

      <Button
        type="button"
        size="sm"
        :disabled="disabled || sending || !command.trim()"
        @click="handleSubmit"
      >
        <Send class="size-3.5" />
        Send
      </Button>
    </div>
  </div>
</template>
