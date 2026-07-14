<script setup lang="ts">
import { computed } from 'vue'
import {
  Ban,
  Eye,
  MessageSquare,
  MoreVertical,
  UserRound,
  UserRoundX,
} from '@lucide/vue'

import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'

import type {
  PlayerAction,
  PlayerListEntry,
} from '@/types/player'

const props = defineProps<{
  player: PlayerListEntry
}>()

const emit = defineEmits<{
  action: [
    action: PlayerAction,
    player: PlayerListEntry,
  ]
}>()

const initials = computed(() => {
  const words = props.player.name
    .trim()
    .split(/\s+/)
    .filter(Boolean)

  return words
    .slice(0, 2)
    .map(word => word.charAt(0).toUpperCase())
    .join('')
})

const subtitle = computed(() => {
  if (props.player.presence === 'offline') {
    return 'Offline'
  }

  return props.player.location
    ? `Playing in ${props.player.location}`
    : 'Playing'
})
</script>

<template>
  <div
    class="
      group flex min-w-0 items-center gap-3
      border-b px-4 py-3
      transition-colors hover:bg-sidebar-accent/60
    "
  >
    <div
      class="
        flex size-9 shrink-0 items-center justify-center
        rounded-full bg-muted text-xs font-medium
        text-muted-foreground
      "
    >
      {{ initials }}
    </div>

    <div class="min-w-0 flex-1">
      <p class="truncate text-sm font-medium">
        {{ player.name }}
      </p>

      <p
        class="truncate text-xs"
        :class="
          player.presence === 'playing'
            ? 'text-emerald-500'
            : 'text-muted-foreground'
        "
      >
        {{ subtitle }}
      </p>
    </div>

    <Badge
      variant="secondary"
      class="shrink-0 px-1.5 font-mono text-[10px]"
    >
      {{ player.id }}
    </Badge>

    <DropdownMenu>
      <DropdownMenuTrigger as-child>
        <Button
          type="button"
          variant="ghost"
          size="icon"
          class="
            size-8 shrink-0 text-muted-foreground
            opacity-70 hover:opacity-100
          "
        >
          <MoreVertical class="size-4" />

          <span class="sr-only">
            Player actions
          </span>
        </Button>
      </DropdownMenuTrigger>

      <DropdownMenuContent
        side="left"
        align="start"
        class="w-48"
      >
        <DropdownMenuItem
          @select="emit('action', 'details', player)"
        >
          <UserRound />
          Player details
        </DropdownMenuItem>

        <DropdownMenuItem
          @select="emit('action', 'message', player)"
        >
          <MessageSquare />
          Send message
        </DropdownMenuItem>

        <DropdownMenuItem
          v-if="player.presence === 'playing'"
          @select="emit('action', 'spectate', player)"
        >
          <Eye />
          Spectate
        </DropdownMenuItem>

        <DropdownMenuSeparator />

        <DropdownMenuItem
          v-if="player.presence === 'playing'"
          class="text-amber-500 focus:text-amber-500"
          @select="emit('action', 'kick', player)"
        >
          <UserRoundX />
          Kick player
        </DropdownMenuItem>

        <DropdownMenuItem
          class="text-destructive focus:text-destructive"
          @select="emit('action', 'ban', player)"
        >
          <Ban />
          Ban player
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  </div>
</template>