<script setup lang="ts">
import { Button } from '@/components/ui/button'
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from './ui/dialog'
import { Input } from './ui/input'
import {
    FormControl,
    FormDescription,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from './ui/form'
import { ScrollArea } from './ui/scroll-area'

import { useForm } from 'vee-validate'
import * as z from 'zod'
import { toTypedSchema } from '@vee-validate/zod'
import { open } from '@tauri-apps/plugin-dialog'

import { ref } from 'vue'

import { useRouter } from 'vue-router'
import {
  initializeInstallationEvents,
  ManagedServer,
  prepareServerInstallation,
  startServerInstallation,
} from '@/stores/server-installation'
import { useServerStore } from '@/stores/server.store'
import { Plus } from '@lucide/vue'

const router = useRouter()

const emit = defineEmits<{
    created: [server: ManagedServer]
}>()

const isCreating = ref(false)

const formSchema = toTypedSchema(z.object({
    name: z
        .string()
        .min(2, 'Name must contain at least 2 characters.')
        .max(50),

    licenseKey: z
        .string()
        .min(1, 'License key is required.'),

    directory: z
        .string()
        .min(1, 'Directory is required.'),
    // projectName: z.string().optional(),
    // description: z.string().optional(),
    // tags: z.string().optional(),
    // locale: z.string().optional(),
    // maxClients: z.number().optional(),
    // steamWebApiKey: z.string().optional()
}))

const form = useForm({
    validationSchema: formSchema,
})


async function selectDirectory(): Promise<void> {
    const selectedDirectory = await open({
        directory: true,
        multiple: false,
        title: 'Select server directory',
    })

    if (typeof selectedDirectory === 'string') {
        form.setFieldValue('directory', selectedDirectory)
    }
}

const onSubmit = form.handleSubmit(
  async values => {
    const serverId = crypto.randomUUID()

    try {
      isCreating.value = true

      await initializeInstallationEvents()

      prepareServerInstallation(
        serverId,
        values.name,
      )

      dialogOpen.value = false

      await router.push(
        `/servers/${serverId}`,
      )

      const server = await startServerInstallation(
        serverId,
        values,
      )

      upsertServer(server)
      emit('created', server)

      form.resetForm()
    } catch (error) {
      console.error(
        'Server installation failed:',
        error,
      )
    } finally {
      isCreating.value = false
    }
  },

  invalidSubmission => {
    console.error(
      'Invalid form submission:',
      invalidSubmission,
    )
  },
)

const {
  upsertServer,
} = useServerStore()

const props = withDefaults(
  defineProps<{
    showTrigger?: boolean
  }>(),
  {
    showTrigger: true,
  },
)

const dialogOpen = defineModel<boolean>('open', {
  default: false,
})
</script>

<template>
    <Dialog v-model:open="dialogOpen">
      <DialogTrigger
        v-if="props.showTrigger"
        as-child
      >
        <slot name="trigger">
          <Button type="button">
            <Plus />
            Create Server
          </Button>
        </slot>
      </DialogTrigger>

        <DialogContent class="sm:max-w-106.25">
            <form class="grid gap-4" @submit.prevent="onSubmit">
                <DialogHeader>
                    <DialogTitle>Create Server</DialogTitle>

                    <DialogDescription>
                        Fill the form to create a new server.
                    </DialogDescription>
                </DialogHeader>

                <ScrollArea class="h-100 rounded-md p-0">
                    <div class="p-1 grid gap-4">
                        <FormField v-slot="{ componentField }" name="name">
                            <FormItem>
                                <FormLabel>Name</FormLabel>

                                <FormControl>
                                    <Input type="text" placeholder="FXServer, but unconfigured"
                                        v-bind="componentField" />
                                </FormControl>

                                <FormDescription>
                                    Set your server's hostname. This is not
                                    usually shown anywhere in listings.
                                </FormDescription>

                                <FormMessage />
                            </FormItem>
                        </FormField>

                        <FormField v-slot="{ componentField }" name="licenseKey">
                            <FormItem>
                                <FormLabel>License Key</FormLabel>

                                <FormControl>
                                    <Input type="text" placeholder="Your Cfx.re license key" v-bind="componentField" />
                                </FormControl>

                                <FormDescription>
                                    License key for your server.

                                    <a class="underline" target="_blank" rel="noreferrer" href="https://portal.cfx.re">
                                        https://portal.cfx.re
                                    </a>
                                </FormDescription>

                                <FormMessage />
                            </FormItem>
                        </FormField>

                        <FormField v-slot="{ componentField }" name="directory">
                            <FormItem>
                                <FormLabel>Directory</FormLabel>

                                <FormControl>
                                    <Input type="text" placeholder="Select a directory..." readonly
                                        class="cursor-pointer" v-bind="componentField" @click="selectDirectory" />
                                </FormControl>

                                <FormDescription>
                                    The directory where the FiveM server will be
                                    installed.
                                </FormDescription>

                                <FormMessage />
                            </FormItem>
                        </FormField>
                    </div>
                </ScrollArea>


                <DialogFooter>
                    <DialogClose as-child>
                        <Button type="button" variant="outline" :disabled="isCreating">
                            Cancel
                        </Button>
                    </DialogClose>

                    <Button type="submit" :disabled="isCreating">
                        {{ isCreating ? 'Creating...' : 'Create' }}
                    </Button>
                </DialogFooter>
            </form>
        </DialogContent>
    </Dialog>
</template>