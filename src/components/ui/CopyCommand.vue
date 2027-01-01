<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import AppIcon from '../AppIcon.vue'

const props = defineProps<{ command: string }>()
const feedback = ref<'Copied' | 'Copy failed' | null>(null)
const copied = computed(() => feedback.value === 'Copied')
const label = computed(() => copied.value ? 'Command copied' : `${feedback.value ? 'Copy failed. ' : ''}Copy command: ${props.command}`)
let timer: ReturnType<typeof setTimeout> | undefined
onBeforeUnmount(() => clearTimeout(timer))

function fallbackCopy(): boolean {
  const focused = document.activeElement
  const field = document.createElement('textarea')
  field.value = props.command
  field.setAttribute('readonly', '')
  field.style.position = 'fixed'
  field.style.opacity = '0'
  document.body.append(field)
  try {
    field.select()
    return document.execCommand('copy')
  } catch {
    return false
  } finally {
    field.remove()
    if (focused instanceof HTMLElement) focused.focus({ preventScroll: true })
  }
}

async function copy(): Promise<void> {
  try {
    await navigator.clipboard.writeText(props.command)
    feedback.value = 'Copied'
  } catch {
    feedback.value = fallbackCopy() ? 'Copied' : 'Copy failed'
  }
  clearTimeout(timer)
  timer = setTimeout(() => { feedback.value = null }, 1500)
}
</script>

<template>
  <button type="button" class="command-copy" :class="{ copied, failed: feedback === 'Copy failed' }" :aria-label="label" @click="copy">
    <code>{{ command }}</code>
    <span class="command-copy-state" aria-hidden="true"><span v-if="feedback">{{ feedback }}</span><AppIcon :name="copied ? 'check' : 'copy'" :size="13"/></span>
  </button>
</template>
