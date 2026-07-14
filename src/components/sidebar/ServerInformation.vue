<script setup lang="ts">
import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
} from '@/components/ui/sidebar'

const props = withDefaults(
  defineProps<{
    status?: string
    processStatus?: string
    whitelistEnabled?: boolean
  }>(),
  {
    status: 'offline',
    processStatus: 'stopped',
    whitelistEnabled: false,
  },
)

function statusColor(value: string): string {
  switch (value.toLowerCase()) {
    case 'running':
    case 'online':
      return 'bg-emerald-500'

    case 'loading':
    case 'starting':
    case 'installing':
    case 'downloading':
    case 'extracting':
    case 'cloning':
      return 'bg-amber-400'

    case 'error':
    case 'failed':
      return 'bg-destructive'

    default:
      return 'bg-muted-foreground'
  }
}

function capitalize(value: string): string {
  if (!value) {
    return 'Unknown'
  }

  return value.charAt(0).toUpperCase() + value.slice(1)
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
      Server information
    </SidebarGroupLabel>

    <SidebarGroupContent>
      <dl class="space-y-2 px-2 text-xs">
        <div class="flex items-center justify-between gap-3">
          <dt class="font-medium text-sidebar-foreground/75">
            Server Status:
          </dt>

          <dd class="flex min-w-0 items-center gap-1.5">
            <span
              class="size-1.5 shrink-0 rounded-full"
              :class="statusColor(props.status)"
            />

            <span class="truncate text-sidebar-foreground/60">
              {{ capitalize(props.status) }}
            </span>
          </dd>
        </div>

        <div class="flex items-center justify-between gap-3">
          <dt class="font-medium text-sidebar-foreground/75">
            Server Process:
          </dt>

          <dd class="flex min-w-0 items-center gap-1.5">
            <span
              class="size-1.5 shrink-0 rounded-full"
              :class="statusColor(props.processStatus)"
            />

            <span class="truncate text-sidebar-foreground/60">
              {{ capitalize(props.processStatus) }}
            </span>
          </dd>
        </div>

        <div class="flex items-center justify-between gap-3">
          <dt class="font-medium text-sidebar-foreground/75">
            Whitelist:
          </dt>

          <dd class="flex min-w-0 items-center gap-1.5">
            <span
              class="size-1.5 shrink-0 rounded-full"
              :class="
                props.whitelistEnabled
                  ? 'bg-emerald-500'
                  : 'bg-muted-foreground'
              "
            />

            <span class="truncate text-sidebar-foreground/60">
              {{ props.whitelistEnabled ? 'Enabled' : 'Disabled' }}
            </span>
          </dd>
        </div>
      </dl>
    </SidebarGroupContent>
  </SidebarGroup>
</template>