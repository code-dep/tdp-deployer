<script setup lang="ts">
import { ArrowUpRight, FolderCode } from '@lucide/vue'

import { Button } from '@/components/ui/button'
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty'

import CreateServerDialog from '@/components/CreateServerDialog.vue'

import type { ManagedServer } from '@/types/server'

const emit = defineEmits<{
  created: [server: ManagedServer]
}>()

function handleCreated(server: ManagedServer): void {
  emit('created', server)
}
</script>

<template>
  <div class="flex h-full w-full items-center justify-center p-6">
    <Empty class="w-full max-w-md">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <FolderCode />
        </EmptyMedia>

        <EmptyTitle>No Servers Yet</EmptyTitle>

        <EmptyDescription>
          You haven't created any servers yet. Get started by creating
          your first server.
        </EmptyDescription>
      </EmptyHeader>

      <EmptyContent>
        <div class="flex gap-2">
          <CreateServerDialog @created="handleCreated" />

          <Button type="button" variant="outline">
            Import Server
          </Button>
        </div>
      </EmptyContent>

      <Button
        variant="link"
        as-child
        class="text-muted-foreground"
        size="sm"
      >
        <a href="#">
          Learn More
          <ArrowUpRight />
        </a>
      </Button>
    </Empty>
  </div>
</template>