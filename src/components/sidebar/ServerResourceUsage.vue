<script setup lang="ts">
import { computed } from 'vue'
import {
  Cpu,
  MemoryStick,
} from '@lucide/vue'

import {
  SidebarGroup,
  SidebarGroupContent,
} from '@/components/ui/sidebar'

const props = withDefaults(
  defineProps<{
    cpuPercent?: number
    cpuDescription?: string

    memoryPercent?: number
    memoryDescription?: string
  }>(),
  {
    cpuPercent: 0,
    cpuDescription: 'No data',

    memoryPercent: 0,
    memoryDescription: 'No data',
  },
)

const safeCpuPercent = computed(() => {
  return Math.min(100, Math.max(0, props.cpuPercent))
})

const safeMemoryPercent = computed(() => {
  return Math.min(100, Math.max(0, props.memoryPercent))
})
</script>

<template>
  <SidebarGroup
    class="
      p-0
      group-data-[collapsible=icon]:hidden
    "
  >
    <SidebarGroupContent class="space-y-5 px-2">
      <section class="space-y-2">
        <div class="flex items-center gap-2">
          <Cpu class="size-4 text-sidebar-foreground/75" />

          <span class="text-sm font-medium">
            CPU Usage
          </span>
        </div>

        <div class="h-1.5 overflow-hidden rounded-full bg-sidebar-accent">
          <div
            class="
              h-full rounded-full bg-sky-500
              transition-[width] duration-300
            "
            :style="{
              width: `${safeCpuPercent}%`,
            }"
          />
        </div>

        <p class="text-[10px] text-sidebar-foreground/50">
          {{ safeCpuPercent }}% · {{ cpuDescription }}
        </p>
      </section>

      <section class="space-y-2">
        <div class="flex items-center gap-2">
          <MemoryStick class="size-4 text-sidebar-foreground/75" />

          <span class="text-sm font-medium">
            Memory Usage
          </span>
        </div>

        <div class="h-1.5 overflow-hidden rounded-full bg-sidebar-accent">
          <div
            class="
              h-full rounded-full bg-violet-500
              transition-[width] duration-300
            "
            :style="{
              width: `${safeMemoryPercent}%`,
            }"
          />
        </div>

        <p class="text-[10px] text-sidebar-foreground/50">
          {{ safeMemoryPercent }}% · {{ memoryDescription }}
        </p>
      </section>
    </SidebarGroupContent>
  </SidebarGroup>
</template>