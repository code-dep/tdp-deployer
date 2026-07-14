<script setup lang="ts">
import {
  computed,
  nextTick,
  ref,
  watch,
} from 'vue'

import { highlightConsoleLine } from '@/lib/console-highlight'
import { Skeleton } from '@/components/ui/skeleton'

const props = withDefaults(
  defineProps<{
    lines: string[]
    loading?: boolean
    autoScroll?: boolean
  }>(),
  {
    loading: false,
    autoScroll: true,
  },
)

const viewportRef = ref<HTMLDivElement | null>(null)
const stickToBottom = ref(true)

const highlightedLines = computed(() => {
  return props.lines.map(line => highlightConsoleLine(line || ' '))
})

function handleScroll(): void {
  const viewport = viewportRef.value

  if (!viewport) {
    return
  }

  const distanceFromBottom =
    viewport.scrollHeight -
    viewport.scrollTop -
    viewport.clientHeight

  stickToBottom.value = distanceFromBottom < 48
}

async function scrollToBottom(): Promise<void> {
  await nextTick()

  const viewport = viewportRef.value

  if (!viewport) {
    return
  }

  viewport.scrollTop = viewport.scrollHeight
}

watch(
  () => props.lines.length,
  async () => {
    if (props.autoScroll && stickToBottom.value) {
      await scrollToBottom()
    }
  },
)

watch(
  () => props.loading,
  async (isLoading, wasLoading) => {
    if (wasLoading && !isLoading) {
      await scrollToBottom()
    }
  },
)
</script>

<template>
  <div class="live-console-output flex min-h-0 flex-1 flex-col">
    <div
      v-if="loading && lines.length === 0"
      class="flex min-h-0 flex-1 flex-col gap-3 p-6"
    >
      <Skeleton class="h-4 w-56" />
      <Skeleton class="h-4 w-full" />
      <Skeleton class="h-4 w-5/6" />
      <Skeleton class="h-4 w-4/6" />
    </div>

    <div
      v-else-if="lines.length === 0"
      class="
        flex min-h-0 flex-1 items-center justify-center
        p-8 text-center
      "
    >
      <div>
        <p class="text-sm font-medium">
          No console output yet
        </p>

        <p class="mt-1 text-sm text-muted-foreground">
          Start the server to stream logs here.
        </p>
      </div>
    </div>

    <div
      v-else
      ref="viewportRef"
      class="live-console-viewport"
      @scroll="handleScroll"
    >
      <pre class="live-console-content"><code><span
        v-for="(line, index) in highlightedLines"
        :key="index"
        class="live-console-line"
        v-html="line"
      /></code></pre>
    </div>
  </div>
</template>

<style scoped>
.live-console-output {
  background: var(--console-bg);
}

.live-console-viewport {
  min-height: 0;
  flex: 1;
  overflow: auto;
  padding: 1rem;
}

.live-console-content {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.8125rem;
  line-height: 1.5rem;
  color: var(--console-text);
  white-space: pre;
  tab-size: 2;
}

.live-console-line {
  display: block;
}

.live-console-output :deep(.console-line-tag) {
  color: var(--console-muted);
  font-weight: 600;
}

.live-console-output :deep(.console-line-default) {
  color: var(--console-text);
}

.live-console-output :deep(.console-line-muted),
.live-console-output :deep(.console-line-info) {
  color: var(--console-info);
}

.live-console-output :deep(.console-line-success) {
  color: var(--console-success);
}

.live-console-output :deep(.console-line-warning) {
  color: var(--console-warning);
}

.live-console-output :deep(.console-line-error) {
  color: var(--console-error);
}

.live-console-output :deep(.console-line-command) {
  color: var(--console-command);
  font-weight: 600;
}
</style>
