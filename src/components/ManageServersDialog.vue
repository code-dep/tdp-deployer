<script setup lang="ts">
import {
  computed,
  ref,
  watch,
} from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'

import ManageServerRow from '@/components/ManageServerRow.vue'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { ScrollArea } from '@/components/ui/scroll-area'

import { useServerStore } from '@/stores/server.store'

const open = defineModel<boolean>('open', {
  default: false,
})

const router = useRouter()

const {
  servers,
  updateServerName,
  deleteServer,
} = useServerStore()

const savingServerId = ref<string | null>(null)
const deletingServerId = ref<string | null>(null)

const configuredServers = computed(() => servers.value)

watch(open, isOpen => {
  if (!isOpen) {
    savingServerId.value = null
    deletingServerId.value = null
  }
})

async function handleSaveName(
  serverId: string,
  name: string,
): Promise<void> {
  try {
    savingServerId.value = serverId

    await updateServerName(serverId, name)
    toast.success('Server name updated')
  } catch (cause) {
    toast.error(getErrorMessage(cause))
  } finally {
    savingServerId.value = null
  }
}

async function handleDelete(serverId: string): Promise<void> {
  try {
    deletingServerId.value = serverId

    await deleteServer(serverId)
    toast.success('Server removed')

    if (servers.value.length === 0) {
      open.value = false
      await router.push('/')
      return
    }

    const currentRouteId = router.currentRoute.value.params.id

    if (currentRouteId === serverId) {
      await router.push(`/servers/${servers.value[0].id}`)
    }
  } catch (cause) {
    toast.error(getErrorMessage(cause))
  } finally {
    deletingServerId.value = null
  }
}

function getErrorMessage(cause: unknown): string {
  if (cause instanceof Error) {
    return cause.message
  }

  if (typeof cause === 'string') {
    return cause
  }

  return 'Unable to update servers.'
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent class="max-w-2xl">
      <DialogHeader>
        <DialogTitle>
          Manage servers
        </DialogTitle>

        <DialogDescription>
          Rename configured servers or remove them from TDP Deployer.
        </DialogDescription>
      </DialogHeader>

      <ScrollArea
        class="max-h-[min(28rem,calc(100vh-12rem))] pr-3"
      >
        <div
          v-if="configuredServers.length === 0"
          class="py-8 text-center text-sm text-muted-foreground"
        >
          No configured servers yet.
        </div>

        <div
          v-else
          class="space-y-3"
        >
          <ManageServerRow
            v-for="server in configuredServers"
            :key="server.id"
            :server="server"
            :saving="savingServerId === server.id"
            :deleting="deletingServerId === server.id"
            @save="handleSaveName(server.id, $event)"
            @delete="handleDelete(server.id)"
          />
        </div>
      </ScrollArea>
    </DialogContent>
  </Dialog>
</template>
