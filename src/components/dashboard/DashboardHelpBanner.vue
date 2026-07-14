<script setup lang="ts">
import { Button } from '@/components/ui/button'
</script>

<template>
  <section
    class="
      flex flex-col justify-between gap-4
      rounded-xl border bg-card px-5 py-4
      sm:flex-row sm:items-center
    "
  >
    <p class="text-sm text-muted-foreground">
      We're here to help make your experience better.
      Running into issues? Don't be afraid to explore.
    </p>

    <Button
      type="button"
      size="sm"
      variant="secondary"
    >
      Learn More
    </Button>
  </section>
</template>