<script setup lang="ts">
import {
  computed,
  onMounted,
  onUnmounted,
  ref,
  watch,
} from 'vue'
import { useRoute } from 'vue-router'
import { useIntervalFn } from '@vueuse/core'
import { toast } from 'vue-sonner'

import LiveConsoleHeader from '@/components/console/LiveConsoleHeader.vue'
import LiveConsoleInput from '@/components/console/LiveConsoleInput.vue'
import LiveConsoleOutput from '@/components/console/LiveConsoleOutput.vue'
import LiveConsoleStatusBar from '@/components/console/LiveConsoleStatusBar.vue'

import {
  readServerConsoleLogs,
  sendServerConsoleCommand,
} from '@/stores/server-console.store'
import { processConsoleLine } from '@/lib/console-highlight'
import { useServerStore } from '@/stores/server.store'
import { serverInstallations } from '@/stores/server-installation'
import {
  serverRuntimeStates,
  startServer,
} from '@/stores/server-runtime.store'

const POLL_INTERVAL_MS = 1500

const route = useRoute()

const {
  servers,
} = useServerStore()

const serverId = computed(() => {
  const value = (
    route.params as {
      id?: string | string[]
    }
  ).id

  return Array.isArray(value)
    ? value[0] ?? ''
    : value ?? ''
})

const selectedServer = computed(() => {
  return servers.value.find(
    server => server.id === serverId.value,
  )
})

const installation = computed(() => {
  return serverInstallations[serverId.value]
})

const serverName = computed(() => {
  return (
    selectedServer.value?.name ??
    installation.value?.name ??
    'FiveM Server'
  )
})

const runtimeState = computed(() => {
  return serverRuntimeStates[serverId.value]
})

const serverStatus = computed(() => {
  return (
    runtimeState.value?.status ??
    selectedServer.value?.status ??
    installation.value?.status ??
    'offline'
  )
})

const lines = ref<string[]>([])
const pendingPartial = ref('')
const logOffset = ref<number | null>(null)
const loading = ref(false)
const sending = ref(false)
const paused = ref(false)
const loadError = ref<string | null>(null)
const commandDraft = ref('')

const canSendCommands = computed(() => {
  return serverStatus.value === 'running'
})

const inputHint = computed(() => {
  if (canSendCommands.value) {
    return 'Commands are sent directly to FXServer stdin.'
  }

  if (serverStatus.value === 'running') {
    return 'The server is running, but this app session cannot send commands. Restart the server from TDP Deployer.'
  }

  return 'Start the server from TDP Deployer to send commands.'
})

function appendLogContent(
  content: string,
  replace = false,
): void {
  if (!content && !replace) {
    return
  }

  const combined = replace
    ? content
    : `${pendingPartial.value}${content}`

  const parts = combined.split('\n')
  pendingPartial.value = parts.pop() ?? ''

  const completeLines = parts.flatMap(line => {
    return processConsoleLine(line)
  })

  if (replace) {
    lines.value = completeLines
    return
  }

  if (!completeLines.length) {
    return
  }

  lines.value = [
    ...lines.value,
    ...completeLines,
  ]
}

async function fetchLogs(
  reset = false,
): Promise<void> {
  if (!serverId.value || paused.value) {
    return
  }

  try {
    if (reset) {
      loading.value = true
      logOffset.value = null
      pendingPartial.value = ''
    }

    loadError.value = null

    let keepReading = true

    while (keepReading) {
      const chunk = await readServerConsoleLogs(
        serverId.value,
        logOffset.value ?? undefined,
      )

      if (reset && logOffset.value === null) {
        appendLogContent(chunk.content, true)
      } else if (chunk.content) {
        appendLogContent(chunk.content)
      }

      logOffset.value = chunk.offset
      keepReading = chunk.truncated && !paused.value
      reset = false
    }
  } catch (cause) {
    loadError.value = getErrorMessage(cause)

    if (!lines.value.length) {
      toast.error(loadError.value)
    }
  } finally {
    loading.value = false
  }
}

async function handleSendCommand(command: string): Promise<void> {
  if (!canSendCommands.value) {
    return
  }

  try {
    sending.value = true

    lines.value = [
      ...lines.value,
      `> ${command}`,
    ]

    await sendServerConsoleCommand(
      serverId.value,
      command,
    )

    await fetchLogs()
  } catch (cause) {
    toast.error(getErrorMessage(cause))
  } finally {
    sending.value = false
  }
}

function clearConsole(): void {
  lines.value = []
  pendingPartial.value = ''
}

async function reloadConsole(): Promise<void> {
  lines.value = []
  pendingPartial.value = ''
  await fetchLogs(true)
}

function togglePause(): void {
  paused.value = !paused.value

  if (!paused.value) {
    void fetchLogs()
  }
}

function getErrorMessage(cause: unknown): string {
  if (cause instanceof Error) {
    return cause.message
  }

  if (typeof cause === 'string') {
    return cause
  }

  return 'Unable to load console output.'
}

const {
  pause: pausePolling,
  resume: resumePolling,
} = useIntervalFn(
  () => {
    void fetchLogs()
  },
  POLL_INTERVAL_MS,
  {
    immediate: false,
  },
)

onMounted(() => {
  void fetchLogs(true)
  resumePolling()
})

onUnmounted(() => {
  pausePolling()
})

watch(serverId, () => {
  clearConsole()
  paused.value = false
  void fetchLogs(true)
})

watch(paused, isPaused => {
  if (isPaused) {
    pausePolling()
    return
  }

  resumePolling()
  void fetchLogs()
})
</script>

<template>
  <div class="flex h-full min-h-0 flex-col overflow-hidden bg-background">
    <LiveConsoleHeader
      :server-name="serverName"
      :status="serverStatus"
      :paused="paused"
      :loading="loading"
      @clear="clearConsole"
      @reload="reloadConsole"
      @toggle-pause="togglePause"
    />

    <div
      v-if="loadError && !lines.length"
      class="flex flex-1 items-center justify-center p-6"
    >
      <div class="max-w-md text-center">
        <h2 class="font-semibold">
          Unable to load console output
        </h2>

        <p class="mt-2 text-sm text-destructive">
          {{ loadError }}
        </p>

        <button
          type="button"
          class="
            mt-4 text-sm font-medium text-primary
            hover:underline
          "
          @click="startServer(serverId)"
        >
          Try starting the server
        </button>
      </div>
    </div>

    <div
      v-else
      class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden"
    >
      <LiveConsoleOutput
        :lines="lines"
        :loading="loading"
        :auto-scroll="!paused"
      />

      <LiveConsoleInput
        v-model:command="commandDraft"
        :disabled="!canSendCommands"
        :sending="sending"
        :hint="inputHint"
        @send="handleSendCommand"
      />

      <LiveConsoleStatusBar
        :line-count="lines.length"
        :status="serverStatus"
        :can-send-commands="canSendCommands"
        :paused="paused"
      />
    </div>
  </div>
</template>
