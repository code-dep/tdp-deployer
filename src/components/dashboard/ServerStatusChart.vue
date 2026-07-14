<script setup lang="ts">
import { computed, ref } from 'vue'

const tickTimeValues = [
  22, 34, 18, 46, 32, 25, 38, 29,
  41, 36, 48, 31, 27, 45, 34, 52,
  29, 39, 43, 36, 25, 31, 46, 40,
  49, 35, 28, 44, 32, 37, 50, 43,
  24, 35, 30, 42, 39, 27, 46, 33,
  29, 41, 36, 26, 47, 56, 32, 44,
]

const playerValues = [
  18, 22, 20, 25, 27, 31, 29, 32,
  30, 34, 36, 33, 38, 40, 37, 41,
  42, 39, 45, 43, 40, 46, 49, 47,
  52, 48, 51, 55, 54, 58, 60, 57,
  56, 61, 63, 59, 62, 65, 67, 64,
  68, 70, 66, 72, 74, 71, 76, 73,
]

const selectedMetric = ref<'tick' | 'players'>('tick')

const values = computed(() => {
  return selectedMetric.value === 'tick'
    ? tickTimeValues
    : playerValues
})

const maxValue = computed(() => {
  return Math.max(...values.value)
})
</script>

<template>
  <section
    class="
      flex min-h-96 flex-col
      rounded-xl border bg-card p-6
    "
  >
    <div
      class="
        flex flex-col justify-between gap-4
        sm:flex-row sm:items-start
      "
    >
      <div>
        <h3 class="font-semibold">
          Server Status
        </h3>

        <p class="mt-1 text-xs text-muted-foreground">
          Last updated 30m ago
        </p>
      </div>

      <div class="flex items-center gap-4 text-xs">
        <button
          type="button"
          class="flex items-center gap-2"
          @click="selectedMetric = 'players'"
        >
          <span
            class="size-2 rounded-full"
            :class="
              selectedMetric === 'players'
                ? 'bg-emerald-500'
                : 'bg-muted-foreground'
            "
          />

          Players Online
        </button>

        <button
          type="button"
          class="flex items-center gap-2"
          @click="selectedMetric = 'tick'"
        >
          <span
            class="size-2 rounded-full"
            :class="
              selectedMetric === 'tick'
                ? 'bg-sky-500'
                : 'bg-muted-foreground'
            "
          />

          Tick Time
        </button>
      </div>
    </div>

    <div
      class="
        relative mt-8 flex flex-1 items-end
        gap-1 border-b border-l px-3 pt-5
      "
    >
      <div
        class="
          pointer-events-none absolute inset-0
          flex flex-col justify-between
        "
      >
        <span class="border-t border-border/50" />
        <span class="border-t border-border/50" />
        <span class="border-t border-border/50" />
        <span class="border-t border-border/50" />
        <span class="border-t border-border/50" />
      </div>

      <div
        v-for="(value, index) in values"
        :key="index"
        class="
          relative z-10 min-w-0 flex-1
          rounded-t-sm transition-all duration-300
        "
        :class="
          selectedMetric === 'tick'
            ? 'bg-sky-500'
            : 'bg-emerald-500'
        "
        :style="{
          height: `${Math.max(
            4,
            (value / maxValue) * 90,
          )}%`,
        }"
        :title="`${value}`"
      />
    </div>

    <div
      class="
        mt-3 flex justify-between
        text-[10px] text-muted-foreground
      "
    >
      <span>00:00</span>
      <span>06:00</span>
      <span>12:00</span>
      <span>18:00</span>
      <span>24:00</span>
    </div>
  </section>
</template>