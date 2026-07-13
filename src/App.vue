<script setup lang="ts">
import { useColorMode } from '@vueuse/core'
import 'vue-sonner/style.css'

import { Toaster } from '@/components/ui/sonner'

const mode = useColorMode();
</script>

<template>
  <main class="h-screen">
    <router-view />
  </main>
  <Toaster position="top-right" rich-colors close-button />
</template>
