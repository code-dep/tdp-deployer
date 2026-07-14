<script setup lang="ts">
import { computed, type Component } from 'vue'
import { useRoute } from 'vue-router'

import {
  ChevronRight,
  FilePenLine,
  Gauge,
  HardDriveDownload,
  KeyRound,
  LayoutDashboard,
  ListRestart,
  Package,
  ServerCog,
  Settings,
  ShieldCheck,
  TerminalSquare,
  Users,
  Wrench,
} from '@lucide/vue'

import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@/components/ui/collapsible'

import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
} from '@/components/ui/sidebar'

interface NavigationItem {
  title: string
  path: string
  icon: Component
  badge?: string
}

interface NavigationGroup {
  title: string
  icon: Component
  items: NavigationItem[]
}

const props = withDefaults(
  defineProps<{
    serverId: string
    search?: string
    playerCount?: number
    maxPlayers?: number
  }>(),
  {
    search: '',
    playerCount: 0,
    maxPlayers: 100,
  },
)

const route = useRoute()

const featuredItems = computed<NavigationItem[]>(() => [
  {
    title: 'Dashboard',
    path: '',
    icon: LayoutDashboard,
  },
  {
    title: 'Live Console',
    path: '/console',
    icon: TerminalSquare,
  },
  {
    title: 'Players',
    path: '/players',
    icon: Users,
    badge: `${props.playerCount}/${props.maxPlayers}`,
  },
  {
    title: 'CFG Editor',
    path: '/config',
    icon: FilePenLine,
  },
  {
    title: 'Resources',
    path: '/resources',
    icon: Package,
  },
])

const toolGroups = computed<NavigationGroup[]>(() => [
  {
    title: 'Management',
    icon: Wrench,
    items: [
      {
        title: 'Overview',
        path: '/management',
        icon: Gauge,
      },
      {
        title: 'Backups',
        path: '/management/backups',
        icon: HardDriveDownload,
      },
      {
        title: 'Restart schedule',
        path: '/management/scheduler',
        icon: ListRestart,
      },
    ],
  },
  {
    title: 'Settings',
    icon: Settings,
    items: [
      {
        title: 'General',
        path: '/settings',
        icon: ServerCog,
      },
      {
        title: 'Access',
        path: '/settings/access',
        icon: KeyRound,
      },
      {
        title: 'Whitelist',
        path: '/settings/whitelist',
        icon: ShieldCheck,
      },
    ],
  },
])

const normalizedSearch = computed(() => {
  return props.search.trim().toLowerCase()
})

const filteredFeaturedItems = computed(() => {
  if (!normalizedSearch.value) {
    return featuredItems.value
  }

  return featuredItems.value.filter(item =>
    item.title.toLowerCase().includes(normalizedSearch.value),
  )
})

const filteredToolGroups = computed(() => {
  if (!normalizedSearch.value) {
    return toolGroups.value
  }

  return toolGroups.value
    .map(group => ({
      ...group,
      items: group.items.filter(item =>
        item.title.toLowerCase().includes(normalizedSearch.value),
      ),
    }))
    .filter(group => {
      return (
        group.title.toLowerCase().includes(normalizedSearch.value) ||
        group.items.length > 0
      )
    })
})

function serverPath(path: string): string {
  return `/servers/${props.serverId}${path}`
}

function isActive(path: string): boolean {
  const destination = serverPath(path)

  if (!path) {
    return route.path === destination
  }

  return route.path === destination ||
    route.path.startsWith(`${destination}/`)
}

function isGroupActive(group: NavigationGroup): boolean {
  return group.items.some(item => isActive(item.path))
}
</script>

<template>
  <SidebarGroup class="p-0">
    <SidebarGroupLabel
      class="
        px-2 text-[10px] font-semibold uppercase
        tracking-wider text-sidebar-foreground/50
      "
    >
      Featured
    </SidebarGroupLabel>

    <SidebarGroupContent>
      <SidebarMenu>
        <SidebarMenuItem
          v-for="item in filteredFeaturedItems"
          :key="item.title"
        >
          <SidebarMenuButton
            as-child
            :is-active="isActive(item.path)"
            :tooltip="item.title"
          >
            <RouterLink :to="serverPath(item.path)">
              <component :is="item.icon" />

              <span>
                {{ item.title }}
              </span>
            </RouterLink>
          </SidebarMenuButton>

          <SidebarMenuBadge v-if="item.badge">
            {{ item.badge }}
          </SidebarMenuBadge>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarGroupContent>
  </SidebarGroup>

  <SidebarGroup class="p-0">
    <SidebarGroupLabel
      class="
        px-2 text-[10px] font-semibold uppercase
        tracking-wider text-sidebar-foreground/50
      "
    >
      Tools
    </SidebarGroupLabel>

    <SidebarGroupContent>
      <SidebarMenu>
        <SidebarMenuItem
          v-for="group in filteredToolGroups"
          :key="group.title"
        >
          <Collapsible
            class="group/collapsible"
            :default-open="isGroupActive(group)"
          >
            <CollapsibleTrigger as-child>
              <SidebarMenuButton
                :is-active="isGroupActive(group)"
                :tooltip="group.title"
              >
                <component :is="group.icon" />

                <span>
                  {{ group.title }}
                </span>

                <ChevronRight
                  class="
                    ml-auto transition-transform duration-200
                    group-data-[state=open]/collapsible:rotate-90
                  "
                />
              </SidebarMenuButton>
            </CollapsibleTrigger>

            <CollapsibleContent>
              <SidebarMenuSub>
                <SidebarMenuItem
                  v-for="item in group.items"
                  :key="item.title"
                >
                  <SidebarMenuButton
                    as-child
                    :is-active="isActive(item.path)"
                  >
                    <RouterLink :to="serverPath(item.path)">
                      <component :is="item.icon" />

                      <span>
                        {{ item.title }}
                      </span>
                    </RouterLink>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              </SidebarMenuSub>
            </CollapsibleContent>
          </Collapsible>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarGroupContent>
  </SidebarGroup>
</template>