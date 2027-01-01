<script setup lang="ts">
import InstallWarning from './InstallWarning.vue'

defineProps<{ warning: boolean; busy: boolean }>()
defineEmits<{ accept: []; dismiss: [] }>()
</script>

<template>
  <aside class="group start-prompt" aria-labelledby="start-prompt-title">
    <div class="row start-prompt-main">
      <div class="row-copy">
        <h2 id="start-prompt-title" class="row-title">Start at login</h2>
        <p class="row-hint">Keeps alerts running after a restart.</p>
      </div>
      <div class="start-prompt-actions">
        <button class="text-button" :disabled="busy" @click="$emit('dismiss')">Not now</button>
        <button class="button button-small button-primary" :disabled="busy" @click="$emit('accept')">Turn on</button>
      </div>
    </div>
    <InstallWarning v-if="warning" class="start-prompt-warning"/>
  </aside>
</template>
