<script setup lang="ts">

import {

  computed,

  onMounted,

  ref,

  watch,

} from 'vue'

import { useRoute } from 'vue-router'
import { useEventListener } from '@vueuse/core'
import { toast } from 'vue-sonner'



import ConfigCodeEditor from '@/components/editor/ConfigCodeEditor.vue'

import ConfigEditorHeader from '@/components/editor/ConfigEditorHeader.vue'

import ConfigEditorStatusBar from '@/components/editor/ConfigEditorStatusBar.vue'



import {

  readServerConfigFile,

  writeServerConfigFile,

} from '@/stores/server-config.store'

import { useServerStore } from '@/stores/server.store'

import { serverInstallations } from '@/stores/server-installation'



const SERVER_CFG_PATH = 'server.cfg'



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



const draftContent = ref('')

const savedContent = ref('')

const loading = ref(false)

const saving = ref(false)

const loadError = ref<string | null>(null)



const hasUnsavedChanges = computed(() => {

  return draftContent.value !== savedContent.value

})



const lineCount = computed(() => {

  if (!draftContent.value) {

    return 0

  }



  return draftContent.value.split('\n').length

})



async function loadConfig(): Promise<void> {

  if (!serverId.value) {

    return

  }



  try {

    loading.value = true

    loadError.value = null



    const fileContent = await readServerConfigFile(

      serverId.value,

      SERVER_CFG_PATH,

    )



    draftContent.value = fileContent.content

    savedContent.value = fileContent.content

  } catch (cause) {

    loadError.value = getErrorMessage(cause)

    toast.error(loadError.value)

  } finally {

    loading.value = false

  }

}



useEventListener(window, 'keydown', (event: KeyboardEvent) => {
  const isSaveShortcut =
    (event.ctrlKey || event.metaKey) &&
    event.key.toLowerCase() === 's'

  if (!isSaveShortcut) {
    return
  }

  event.preventDefault()

  if (loading.value || saving.value) {
    return
  }

  void saveConfig()
})

async function saveConfig(): Promise<void> {

  if (!hasUnsavedChanges.value) {

    return

  }



  try {

    saving.value = true



    const fileContent = await writeServerConfigFile(

      serverId.value,

      SERVER_CFG_PATH,

      draftContent.value,

    )



    savedContent.value = fileContent.content

  } catch (cause) {

    toast.error(getErrorMessage(cause))

  } finally {

    saving.value = false

  }

}



function discardChanges(): void {

  draftContent.value = savedContent.value

}



async function reloadConfig(): Promise<void> {

  if (hasUnsavedChanges.value) {

    const shouldContinue = window.confirm(

      'Reloading will discard unsaved changes. Continue?',

    )



    if (!shouldContinue) {

      return

    }

  }



  await loadConfig()

}



function getErrorMessage(cause: unknown): string {

  if (cause instanceof Error) {

    return cause.message

  }



  if (typeof cause === 'string') {

    return cause

  }



  return 'Unable to load server.cfg.'

}



onMounted(() => {

  void loadConfig()

})



watch(serverId, () => {

  draftContent.value = ''

  savedContent.value = ''

  void loadConfig()

})

</script>



<template>

  <div class="flex h-full min-h-0 flex-col overflow-hidden bg-background">

    <ConfigEditorHeader

      :server-name="serverName"

      :has-unsaved-changes="hasUnsavedChanges"

      :saving="saving"

      :loading="loading"

      @save="saveConfig"

      @discard="discardChanges"

      @reload="reloadConfig"

    />



    <div

      v-if="loadError && !draftContent"

      class="flex flex-1 items-center justify-center p-6"

    >

      <div class="max-w-md text-center">

        <h2 class="font-semibold">

          Unable to load server.cfg

        </h2>



        <p class="mt-2 text-sm text-destructive">

          {{ loadError }}

        </p>

      </div>

    </div>



    <div

      v-else

      class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden"

    >

      <ConfigCodeEditor

        v-model="draftContent"

        :loading="loading"

      />



      <ConfigEditorStatusBar

        file-path="server.cfg"

        :content="draftContent"

        :has-unsaved-changes="hasUnsavedChanges"

        :line-count="lineCount"

      />

    </div>

  </div>

</template>


