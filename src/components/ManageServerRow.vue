<script setup lang="ts">
import {
  computed,
  ref,
  watch,
} from 'vue'

import { Save, Trash2 } from '@lucide/vue'
import { toast } from 'vue-sonner'

import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'

import type { ManagedServer } from '@/types/server'

const props = defineProps<{
  server: ManagedServer
  saving?: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  save: [name: string]
  delete: []
}>()

const draftName = ref(props.server.name)
const deleteOpen = ref(false)
const deleteConfirmation = ref('')

const hasNameChanges = computed(() => {
  return draftName.value.trim() !== props.server.name
})

const canSaveName = computed(() => {
  return (
    hasNameChanges.value &&
    draftName.value.trim().length >= 2 &&
    !props.saving
  )
})

const canDelete = computed(() => {
  return (
    deleteConfirmation.value === props.server.name &&
    !props.deleting
  )
})

watch(
  () => props.server.name,
  name => {
    draftName.value = name
  },
)

function openDeleteConfirmation(): void {
  deleteOpen.value = true
  deleteConfirmation.value = ''
}

function closeDeleteConfirmation(): void {
  deleteOpen.value = false
  deleteConfirmation.value = ''
}

function handleSaveName(): void {
  const name = draftName.value.trim()

  if (name.length < 2) {
    toast.error('Server name must contain at least 2 characters.')
    return
  }

  emit('save', name)
}

function handleDelete(): void {
  if (!canDelete.value) {
    return
  }

  emit('delete')
}
</script>

<template>
  <div class="rounded-xl border bg-card">
    <div
      class="
        flex flex-col gap-4 p-4
        sm:flex-row sm:items-start
      "
    >
      <div class="min-w-0 flex-1 space-y-3">
        <div>
          <p
            class="
              text-[11px] font-semibold uppercase
              tracking-wider text-muted-foreground
            "
          >
            Server name
          </p>

          <Input
            v-model="draftName"
            class="mt-2"
            :disabled="saving || deleting"
          />
        </div>

        <p class="text-xs text-muted-foreground">
          Port {{ server.gamePort }} ·
          {{ server.rootDirectory }}
        </p>
      </div>

      <div class="flex shrink-0 flex-wrap gap-2 sm:pt-6">
        <Button
          type="button"
          size="sm"
          variant="outline"
          :disabled="!canSaveName"
          @click="handleSaveName"
        >
          <Save class="size-3.5" />
          Save name
        </Button>

        <Button
          v-if="!deleteOpen"
          type="button"
          size="sm"
          variant="outline"
          class="
            text-destructive
            hover:text-destructive
          "
          :disabled="saving || deleting"
          @click="openDeleteConfirmation"
        >
          <Trash2 class="size-3.5" />
          Delete
        </Button>
      </div>
    </div>

    <div
      v-if="deleteOpen"
      class="border-t bg-destructive/5 px-4 py-4"
    >
      <p class="text-sm font-medium text-destructive">
        Delete this server?
      </p>

      <p class="mt-2 text-sm text-muted-foreground">
        This will remove
        <span class="font-medium text-foreground">
          {{ server.name }}
        </span>
        from TDP Deployer. Server files on disk will not be deleted.
      </p>

      <p class="mt-4 text-sm text-muted-foreground">
        To confirm, type
        <span class="font-mono font-medium text-foreground">
          {{ server.name }}
        </span>
        below.
      </p>

      <Input
        v-model="deleteConfirmation"
        class="mt-3"
        :placeholder="server.name"
        :disabled="deleting"
      />

      <div class="mt-4 flex flex-wrap gap-2">
        <Button
          type="button"
          size="sm"
          variant="outline"
          :disabled="deleting"
          @click="closeDeleteConfirmation"
        >
          Cancel
        </Button>

        <Button
          type="button"
          size="sm"
          variant="destructive"
          :disabled="!canDelete"
          @click="handleDelete"
        >
          Delete this server
        </Button>
      </div>
    </div>
  </div>
</template>
