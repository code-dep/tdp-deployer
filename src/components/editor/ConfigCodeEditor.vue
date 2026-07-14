<script setup lang="ts">
import {
  computed,
  ref,
  watch,
} from 'vue'

import { highlightFivemCfg } from '@/lib/fivem-cfg-highlight'
import { Skeleton } from '@/components/ui/skeleton'

const props = withDefaults(
  defineProps<{
    modelValue: string
    loading?: boolean
    disabled?: boolean
  }>(),
  {
    loading: false,
    disabled: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const textareaRef = ref<HTMLTextAreaElement | null>(null)
const backdropRef = ref<HTMLPreElement | null>(null)
const gutterRef = ref<HTMLDivElement | null>(null)

const highlightedContent = computed(() => {
  return highlightFivemCfg(props.modelValue)
})

const lineNumbers = computed(() => {
  const lineCount = Math.max(
    props.modelValue.split('\n').length,
    1,
  )

  return Array.from(
    {
      length: lineCount,
    },
    (_, index) => index + 1,
  )
})

function handleInput(event: Event): void {
  const target = event.target as HTMLTextAreaElement

  emit('update:modelValue', target.value)
}

function syncScroll(event: Event): void {
  const target = event.target as HTMLTextAreaElement
  const scrollTop = target.scrollTop
  const scrollLeft = target.scrollLeft

  if (backdropRef.value) {
    backdropRef.value.scrollTop = scrollTop
    backdropRef.value.scrollLeft = scrollLeft
  }

  if (gutterRef.value) {
    gutterRef.value.scrollTop = scrollTop
  }
}

watch(
  () => props.modelValue,
  () => {
    if (!textareaRef.value) {
      return
    }

    syncScroll({
      target: textareaRef.value,
    } as Event)
  },
)
</script>

<template>
  <div class="cfg-editor flex min-h-0 flex-1 flex-col">
    <div
      v-if="loading"
      class="flex min-h-0 flex-1 flex-col gap-3 p-6"
    >
      <Skeleton class="h-4 w-48" />
      <Skeleton class="h-4 w-full" />
      <Skeleton class="h-4 w-5/6" />
      <Skeleton class="h-4 w-4/6" />
    </div>

    <div
      v-else
      class="flex min-h-0 flex-1 overflow-hidden"
    >
      <div
        ref="gutterRef"
        class="
          cfg-editor-gutter hidden shrink-0 overflow-hidden
          sm:block
        "
        aria-hidden="true"
      >
        <div
          v-for="lineNumber in lineNumbers"
          :key="lineNumber"
          class="cfg-editor-line"
        >
          {{ lineNumber }}
        </div>
      </div>

      <div class="relative min-h-0 min-w-0 flex-1">
        <pre
          ref="backdropRef"
          class="cfg-editor-backdrop"
          aria-hidden="true"
          v-html="highlightedContent"
        />

        <textarea
          ref="textareaRef"
          :value="modelValue"
          :disabled="disabled"
          spellcheck="false"
          autocomplete="off"
          autocorrect="off"
          autocapitalize="off"
          class="cfg-editor-input"
          @input="handleInput"
          @scroll="syncScroll"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.cfg-editor {
  background: var(--cfg-bg);
}

.cfg-editor-gutter {
  width: 3.25rem;
  border-right: 1px solid var(--cfg-border);
  background: var(--cfg-gutter);
  padding-block: 1rem;
  text-align: right;
}

.cfg-editor-line {
  padding-inline: 0.75rem 0.5rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.8125rem;
  line-height: 1.5rem;
  color: var(--cfg-gutter-text);
  user-select: none;
}

.cfg-editor-backdrop,
.cfg-editor-input {
  position: absolute;
  inset: 0;
  margin: 0;
  overflow: auto;
  padding: 1rem;
  border: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.8125rem;
  line-height: 1.5rem;
  white-space: pre;
  word-wrap: normal;
  tab-size: 2;
}

.cfg-editor-backdrop {
  pointer-events: none;
  color: var(--cfg-text);
  background: var(--cfg-bg);
}

.cfg-editor-input {
  resize: none;
  color: transparent;
  caret-color: var(--cfg-caret);
  background: transparent;
  outline: none;
}

.cfg-editor-input:focus-visible {
  outline: none;
}

.cfg-editor-input:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}

.cfg-editor :deep(.cfg-comment) {
  color: var(--cfg-comment);
  font-style: italic;
}

.cfg-editor :deep(.cfg-command) {
  color: var(--cfg-command);
  font-weight: 600;
}

.cfg-editor :deep(.cfg-string) {
  color: var(--cfg-string);
}

.cfg-editor :deep(.cfg-number) {
  color: var(--cfg-number);
}

.cfg-editor :deep(.cfg-keyword) {
  color: var(--cfg-keyword);
  font-weight: 600;
}

.cfg-editor :deep(.cfg-argument) {
  color: var(--cfg-argument);
}
</style>
