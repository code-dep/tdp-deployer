<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    score?: number
  }>(),
  {
    score: 80,
  },
)

const normalizedScore = computed(() => {
  return Math.min(100, Math.max(0, props.score))
})

const circumference = 2 * Math.PI * 46

const strokeOffset = computed(() => {
  return circumference -
    (normalizedScore.value / 100) * circumference
})
</script>

<template>
  <section class="rounded-xl border bg-card p-6">
    <h3 class="font-semibold">
      Server Experience Score
    </h3>

    <p class="mt-1 text-xs text-muted-foreground">
      Last updated 30m ago
    </p>

    <div class="flex min-h-64 items-center justify-center">
      <div class="relative size-40">
        <svg
          viewBox="0 0 120 120"
          class="-rotate-90"
        >
          <circle
            cx="60"
            cy="60"
            r="46"
            fill="none"
            stroke="currentColor"
            stroke-width="9"
            class="text-muted"
          />

          <circle
            cx="60"
            cy="60"
            r="46"
            fill="none"
            stroke="currentColor"
            stroke-width="9"
            stroke-linecap="round"
            class="text-amber-400 transition-all duration-500"
            :stroke-dasharray="circumference"
            :stroke-dashoffset="strokeOffset"
          />
        </svg>

        <div
          class="
            absolute inset-0
            flex items-center justify-center
          "
        >
          <span class="text-3xl font-semibold">
            {{ normalizedScore }}
          </span>
        </div>
      </div>
    </div>

    <div
      class="
        flex items-center justify-center gap-4
        text-[10px] text-muted-foreground
      "
    >
      <span class="flex items-center gap-1">
        <span class="size-2 rounded-full bg-red-500" />
        0–49
      </span>

      <span class="flex items-center gap-1">
        <span class="size-2 rounded-full bg-amber-400" />
        50–89
      </span>

      <span class="flex items-center gap-1">
        <span class="size-2 rounded-full bg-emerald-500" />
        90–100
      </span>
    </div>
  </section>
</template>