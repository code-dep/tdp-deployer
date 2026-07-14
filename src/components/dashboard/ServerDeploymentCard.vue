<script setup lang="ts">
import {
  Megaphone,
  RotateCcw,
  Square,
  UserRoundX,
} from '@lucide/vue'

import { Button } from '@/components/ui/button'

withDefaults(
  defineProps<{
    serverAddress: string
    status?: string
    processStatus?: string
    discordBotEnabled?: boolean
    createdBy?: string
    recentUpdate?: string
  }>(),
  {
    status: 'online',
    processStatus: 'running',
    discordBotEnabled: false,
    createdBy: 'TDP Deployer',
    recentUpdate: 'Updated server.cfg',
  },
)

const emit = defineEmits<{
  stop: []
  restart: []
  announce: []
  kickAll: []
}>()

function statusDotClass(status: string): string {
  switch (status.toLowerCase()) {
    case 'online':
    case 'running':
      return 'bg-emerald-500'

    case 'starting':
    case 'loading':
    case 'installing':
      return 'bg-amber-400'

    case 'error':
    case 'failed':
      return 'bg-destructive'

    default:
      return 'bg-muted-foreground'
  }
}
</script>

<template>
  <section class="space-y-5">
    <div
      class="
        flex flex-col justify-between gap-4
        lg:flex-row lg:items-end
      "
    >
      <div>
        <h2 class="text-xl font-semibold">
          Server Deployment
        </h2>

        <p class="mt-1 text-sm text-muted-foreground">
          The deployment that is available to your community.
        </p>
      </div>

      <div class="flex flex-wrap gap-2">
        <Button
          type="button"
          size="sm"
          variant="outline"
          @click="emit('stop')"
        >
          <Square class="size-3.5" />
          Stop
        </Button>

        <Button
          type="button"
          size="sm"
          variant="outline"
          @click="emit('restart')"
        >
          <RotateCcw class="size-3.5" />
          Restart
        </Button>

        <Button
          type="button"
          size="sm"
          variant="outline"
          @click="emit('announce')"
        >
          <Megaphone class="size-3.5" />
          Announce
        </Button>

        <Button
          type="button"
          size="sm"
          variant="outline"
          @click="emit('kickAll')"
        >
          <UserRoundX class="size-3.5" />
          Kick All Players
        </Button>
      </div>
    </div>

    <div
      class="
        grid overflow-hidden rounded-xl
        border bg-card lg:grid-cols-[1.25fr_1fr]
      "
    >
      <div
        class="
          relative flex min-h-64 items-center justify-center
          overflow-hidden border-b
          bg-linear-to-br from-zinc-800 via-zinc-900 to-black
          lg:border-r lg:border-b-0
        "
      >
        <div
          class="
            absolute inset-0 opacity-30
            [background-image:radial-gradient(circle_at_30%_20%,rgba(34,197,94,.45),transparent_32%),radial-gradient(circle_at_70%_70%,rgba(59,130,246,.35),transparent_35%)]
          "
        />

        <div class="relative z-10 text-center">
          <div
            class="
              mx-auto flex size-16 items-center justify-center
              rounded-2xl border border-white/10
              bg-white/5 text-2xl font-semibold
            "
          >
            V
          </div>

          <p class="mt-4 text-sm font-medium text-white">
            FiveM Server Preview
          </p>

          <p class="mt-1 text-xs text-white/50">
            A server image can be added later
          </p>
        </div>
      </div>

      <div class="grid content-center gap-6 p-6">
        <div>
          <p
            class="
              text-[11px] font-semibold uppercase
              tracking-wider text-muted-foreground
            "
          >
            Server IP Address
          </p>

          <p class="mt-2 font-mono text-sm font-semibold">
            {{ serverAddress }}
          </p>
        </div>

        <div class="grid grid-cols-2 gap-5">
          <div>
            <p
              class="
                text-[11px] font-semibold uppercase
                tracking-wider text-muted-foreground
              "
            >
              Status
            </p>

            <div class="mt-2 flex items-center gap-2 text-sm">
              <span
                class="size-2 rounded-full"
                :class="statusDotClass(status)"
              />

              <span class="capitalize">
                {{ status }}
              </span>
            </div>
          </div>

          <div>
            <p
              class="
                text-[11px] font-semibold uppercase
                tracking-wider text-muted-foreground
              "
            >
              Discord Bot
            </p>

            <div class="mt-2 flex items-center gap-2 text-sm">
              <span
                class="size-2 rounded-full"
                :class="
                  discordBotEnabled
                    ? 'bg-emerald-500'
                    : 'bg-muted-foreground'
                "
              />

              <span>
                {{ discordBotEnabled ? 'Enabled' : 'Disabled' }}
              </span>
            </div>
          </div>
        </div>

        <div>
          <p
            class="
              text-[11px] font-semibold uppercase
              tracking-wider text-muted-foreground
            "
          >
            Created By
          </p>

          <p class="mt-2 text-sm">
            {{ createdBy }}
          </p>
        </div>

        <div>
          <p
            class="
              text-[11px] font-semibold uppercase
              tracking-wider text-muted-foreground
            "
          >
            Recent Update
          </p>

          <p class="mt-2 text-sm text-muted-foreground">
            {{ recentUpdate }}
          </p>
        </div>

        <div class="text-xs text-muted-foreground">
          Process:
          <span class="ml-1 capitalize text-foreground">
            {{ processStatus }}
          </span>
        </div>
      </div>
    </div>
  </section>
</template>