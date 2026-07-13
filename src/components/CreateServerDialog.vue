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
import { toast } from 'vue-sonner'

import { useForm } from 'vee-validate'
import * as z from 'zod'
import { toTypedSchema } from '@vee-validate/zod'
import { open } from '@tauri-apps/plugin-dialog'

import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { onUnmounted, ref } from 'vue'

interface ManagedServer {
    id: string
    name: string

    rootDirectory: string
    binariesDirectory: string
    dataDirectory: string

    projectName: string
    description: string
    tags: string
    locale: string
    maxClients: number

    gamePort: number
    txAdminPort: number

    artifactUrl: string

    status: string
    processId: number | null
    lastError: string | null

    createdAt: number
}

interface ServerInstallProgress {
    serverId: string
    stage: string
    message: string
    progress: number
}

const emit = defineEmits<{
    created: [server: ManagedServer]
}>()

const dialogOpen = ref(false)
const isCreating = ref(false)
const installationProgress = ref<ServerInstallProgress | null>(null)

const unlistenPromise = listen<ServerInstallProgress>(
    'server-install-progress',
    event => {
        installationProgress.value = event.payload
    },
)

onUnmounted(() => {
    void unlistenPromise.then(unlisten => unlisten())
})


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
        isCreating.value = true
        installationProgress.value = null

        const creationPromise = invoke<ManagedServer>(
            'create_server',
            {
                request: values,
            },
        )

        toast.promise(creationPromise, {
            loading: 'Creating FiveM server...',

            success: server => {
                return `${server.name} has been created`
            },

            error: error => {
                return getErrorMessage(error)
            },
        })

        try {
            const server = await creationPromise

            emit('created', server)

            dialogOpen.value = false
            form.resetForm()
        } catch (error) {
            console.error(
                'Server creation failed:',
                getErrorMessage(error),
            )
        } finally {
            isCreating.value = false
        }
    },

    invalidSubmission => {
        const firstError = Object.values(
            invalidSubmission.errors,
        )[0]

        toast.error('Check the form fields', {
            description:
                firstError ??
                'Some required fields are missing or invalid.',
        })
    },
)

function getErrorMessage(error: unknown): string {
    if (error instanceof Error) {
        return error.message
    }

    if (typeof error === 'string') {
        return error
    }

    return 'An unexpected error occurred.'
}
</script>

<template>
    <Dialog v-model:open="dialogOpen">
        <DialogTrigger as-child>
            <Button type="button">
                Create Server
            </Button>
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