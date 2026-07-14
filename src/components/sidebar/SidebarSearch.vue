<script setup lang="ts">
import { Search } from '@lucide/vue'

import { Input } from '@/components/ui/input'

const model = defineModel<string>({
  default: '',
})
</script>

<template>
  <div
    class="
      relative
      group-data-[collapsible=icon]:hidden
    "
  >
    <Search
      class="
        absolute left-3 top-1/2 size-4
        -translate-y-1/2 text-muted-foreground
      "
    />

    <Input
      v-model="model"
      type="search"
      placeholder="Search for settings"
      class="h-9 bg-sidebar-accent/40 pl-9"
    />
  </div>
</template>