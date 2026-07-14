<script setup lang="ts">
import {
  Megaphone,
  Play,
  RotateCcw,
  Square,
  UserRoundCog,
} from '@lucide/vue'

import { toast } from 'vue-sonner'

import { Button } from '@/components/ui/button'

import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
} from '@/components/ui/sidebar'

type ServerAction =
  | 'start'
  | 'restart'
  | 'stop'
  | 'announce'
  | 'manage-players'

const props = defineProps<{
  serverName: string
}>()

const emit = defineEmits<{
  action: [action: ServerAction]
}>()

const controls = [
  {
    action: 'start',
    label: 'Start server',
    icon: Play,
  },
  {
    action: 'restart',
    label: 'Restart server',
    icon: RotateCcw,
  },
  {
    action: 'stop',
    label: 'Stop server',
    icon: Square,
  },
  {
    action: 'announce',
    label: 'Send announcement',
    icon: Megaphone,
  },
  {
    action: 'manage-players',
    label: 'Manage players',
    icon: UserRoundCog,
  },
] as const

function handleAction(action: ServerAction): void {
  emit('action', action)
}
</script>

<template>
  <SidebarGroup
    class="
      p-0
      group-data-[collapsible=icon]:hidden
    "
  >
    <SidebarGroupLabel
      class="
        px-2 text-[10px] font-semibold uppercase
        tracking-wider text-sidebar-foreground/50
      "
    >
      Server controls
    </SidebarGroupLabel>

    <SidebarGroupContent>
      <div
        class="
          grid grid-cols-5 overflow-hidden rounded-md
          border bg-sidebar-accent/20 p-1
        "
      >
        <Button
          v-for="control in controls"
          :key="control.action"
          type="button"
          variant="ghost"
          size="icon"
          class="size-8"
          :title="control.label"
          @click="handleAction(control.action)"
        >
          <component
            :is="control.icon"
            class="size-3.5"
          />

          <span class="sr-only">
            {{ control.label }}
          </span>
        </Button>
      </div>
    </SidebarGroupContent>
  </SidebarGroup>
</template>