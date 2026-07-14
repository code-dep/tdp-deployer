<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { toast } from 'vue-sonner'

import DashboardHelpBanner from '@/components/dashboard/DashboardHelpBanner.vue'
import ExperienceScoreCard from '@/components/dashboard/ExperienceScoreCard.vue'
import ServerDashboardHeader from '@/components/dashboard/ServerDashboardHeader.vue'
import ServerDeploymentCard from '@/components/dashboard/ServerDeploymentCard.vue'
import ServerStatusChart from '@/components/dashboard/ServerStatusChart.vue'

import { useServerStore } from '@/stores/server.store'
import { serverInstallations } from '@/stores/server-installation'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  announceServer,
  restartServer,
  serverRuntimeStates,
  stopServer,
} from '@/stores/server-runtime.store'

const route = useRoute()

const {
  servers,
} = useServerStore()

const serverId = computed(() => {
  const value = (
    route.params as {
      id?: string | string[]
    }
  ).id

  return Array.isArray(value)
    ? value[0] ?? ''
    : value ?? ''
})

const selectedServer = computed(() => {
  return servers.value.find(
    server => server.id === serverId.value,
  )
})

const installation = computed(() => {
  return serverInstallations[serverId.value]
})

const serverName = computed(() => {
  return (
    selectedServer.value?.name ??
    installation.value?.name ??
    'FiveM Server'
  )
})

const serverDescription = computed(() => {
  return (
    selectedServer.value?.description ||
    selectedServer.value?.projectName ||
    'FiveM server deployment'
  )
})

const serverStatus = computed(() => {
  return (
    runtimeState.value?.status ??
    selectedServer.value?.status ??
    installation.value?.status ??
    'offline'
  )
})

const processStatus = computed(() => {
  return runtimeState.value?.status ?? serverStatus.value
})

async function handleStop(): Promise<void> {
  await stopServer(serverId.value)
}

async function handleRestart(): Promise<void> {
  await restartServer(serverId.value)
}

async function handleAnnouncement(): Promise<void> {
  await announceServer(
    serverId.value,
    'Server announcement from TDP Deployer',
  )
}
const serverAddress = computed(() => {
  const port = selectedServer.value?.gamePort ?? 30120

  return `127.0.0.1:${port}`
})

function mockAction(action: string): void {
  toast.info(`${action} is not implemented yet`, {
    description:
      'The Rust server control commands will be added next.',
  })
}

const runtimeState = computed(() => {
  return serverRuntimeStates[serverId.value]
})


function joinServer(): void {
  mockAction('Join server')
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col overflow-hidden bg-background">
    <ServerDashboardHeader
      class="shrink-0"
      :name="serverName"
      :description="serverDescription"
      :can-join="serverStatus === 'running'"
      @join="joinServer"
    />

    <ScrollArea
      class="min-h-0 flex-1"
      viewport-class="
        scroll-fade-y
        scroll-fade-t-4
        scroll-fade-b-8
        scrollbar-none
        overflow-x-hidden
        [--scroll-fade-reveal:64px]
      "
    >
      <div class="mx-auto w-full max-w-7xl space-y-6 p-6 pb-10">
        <ServerDeploymentCard
  :server-address="serverAddress"
  :status="serverStatus"
  :process-status="processStatus"
  :discord-bot-enabled="false"
  created-by="TDP Deployer"
  recent-update="Updated server.cfg"
  @stop="handleStop"
  @restart="handleRestart"
  @announce="handleAnnouncement"
  @kick-all="mockAction('Kick all players')"
/>

        <div
          class="
            grid min-w-0 gap-6
            lg:grid-cols-[18rem_minmax(0,1fr)]
          "
        >
          <ExperienceScoreCard :score="80" />

          <ServerStatusChart />
        </div>

        <DashboardHelpBanner />
      </div>
    </ScrollArea>
  </div>
</template>