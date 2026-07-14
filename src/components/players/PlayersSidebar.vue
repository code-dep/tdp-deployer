<script setup lang="ts">
import { computed, ref } from 'vue'
import { Search, Users } from '@lucide/vue'
import { toast } from 'vue-sonner'

import {
  Sidebar,
  SidebarContent,
  SidebarHeader,
} from '@/components/ui/sidebar'

import { Input } from '@/components/ui/input'
import { ScrollArea } from '@/components/ui/scroll-area'

import PlayerSidebarItem from '@/components/players/PlayerSidebarItem.vue'

import type {
  PlayerAction,
  PlayerListEntry,
  PlayerPresence,
} from '@/types/player'

type PlayerFilter = 'all' | PlayerPresence

defineProps<{
  serverId: string
}>()

const search = ref('')
const selectedFilter = ref<PlayerFilter>('all')

const players = ref<PlayerListEntry[]>([
  {
    id: 123,
    name: 'Joshua Whelan',
    presence: 'playing',
    location: 'City',
    ping: 36,
  },
  {
    id: 124,
    name: 'Anthony Russo',
    presence: 'offline',
  },
  {
    id: 125,
    name: 'Emily Carter',
    presence: 'playing',
    location: 'Sandy Shores',
    ping: 54,
  },
  {
    id: 126,
    name: 'Michael Torres',
    presence: 'offline',
  },
  {
    id: 127,
    name: 'Olivia Bennett',
    presence: 'playing',
    location: 'Paleto Bay',
    ping: 42,
  },
  {
    id: 128,
    name: 'Daniel Foster',
    presence: 'playing',
    location: 'City',
    ping: 69,
  },
])

const filters: Array<{
  value: PlayerFilter
  label: string
}> = [
  {
    value: 'all',
    label: 'All',
  },
  {
    value: 'playing',
    label: 'Playing',
  },
  {
    value: 'offline',
    label: 'Offline',
  },
]

const onlineCount = computed(() => {
  return players.value.filter(
    player => player.presence === 'playing',
  ).length
})

const filteredPlayers = computed(() => {
  const normalizedSearch = search.value
    .trim()
    .toLowerCase()

  return players.value.filter(player => {
    const matchesFilter =
      selectedFilter.value === 'all' ||
      player.presence === selectedFilter.value

    const matchesSearch =
      !normalizedSearch ||
      player.name.toLowerCase().includes(normalizedSearch) ||
      String(player.id).includes(normalizedSearch)

    return matchesFilter && matchesSearch
  })
})

function handlePlayerAction(
  action: PlayerAction,
  player: PlayerListEntry,
): void {
  const labels: Record<PlayerAction, string> = {
    details: 'Open player details',
    message: 'Send message',
    spectate: 'Spectate player',
    kick: 'Kick player',
    ban: 'Ban player',
  }

  toast.info(labels[action], {
    description: `${player.name} · ID ${player.id}. This action is currently mocked.`,
  })
}
</script>

<template>
  <Sidebar
    side="right"
    collapsible="none"
    class="
      hidden h-full shrink-0 border-l
      bg-sidebar md:flex
    "
    style="--sidebar-width: 18rem"
  >
    <SidebarHeader class="shrink-0 gap-0 border-b p-0">
      <div class="px-4 pb-3 pt-4">
        <div class="flex items-center justify-between gap-3">
          <div>
            <h2 class="text-sm font-semibold">
              Players ({{ players.length }})
            </h2>

            <p class="mt-0.5 text-xs text-muted-foreground">
              {{ onlineCount }} currently online
            </p>
          </div>

          <div
            class="
              flex size-8 items-center justify-center
              rounded-md bg-muted
            "
          >
            <Users class="size-4 text-muted-foreground" />
          </div>
        </div>
      </div>

      <div class="flex h-10 items-end gap-5 px-4">
        <button
          v-for="filter in filters"
          :key="filter.value"
          type="button"
          class="
            relative h-full text-xs font-medium
            text-muted-foreground transition-colors
            hover:text-foreground
          "
          :class="{
            'text-emerald-500':
              selectedFilter === filter.value,
          }"
          @click="selectedFilter = filter.value"
        >
          {{ filter.label }}

          <span
            v-if="selectedFilter === filter.value"
            class="
              absolute inset-x-0 bottom-0
              h-0.5 rounded-full bg-emerald-500
            "
          />
        </button>
      </div>
    </SidebarHeader>

    <div class="shrink-0 border-b p-4">
      <div class="relative">
        <Search
          class="
            absolute left-3 top-1/2 size-4
            -translate-y-1/2 text-muted-foreground
          "
        />

        <Input
          v-model="search"
          type="search"
          placeholder="Search for players"
          class="h-9 bg-sidebar-accent/30 pl-9"
        />
      </div>
    </div>

    <SidebarContent class="min-h-0 overflow-hidden p-0">
      <ScrollArea
        class="h-full min-h-0 w-full"
        viewport-class="
          scroll-fade-y
          scroll-fade-t-2
          scroll-fade-b-8
          scrollbar-none
          overflow-x-hidden
          [--scroll-fade-reveal:64px]
        "
      >
        <div v-if="filteredPlayers.length">
          <PlayerSidebarItem
            v-for="player in filteredPlayers"
            :key="player.id"
            :player="player"
            @action="handlePlayerAction"
          />
        </div>

        <div
          v-else
          class="
            flex min-h-48 flex-col
            items-center justify-center px-6 text-center
          "
        >
          <Users class="size-8 text-muted-foreground" />

          <p class="mt-3 text-sm font-medium">
            No players found
          </p>

          <p class="mt-1 text-xs text-muted-foreground">
            Try changing your search or selected filter.
          </p>
        </div>
      </ScrollArea>
    </SidebarContent>
  </Sidebar>
</template>