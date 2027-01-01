<script setup lang="ts">
import { computed } from 'vue'
import { AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogOverlay, AlertDialogPortal, AlertDialogRoot, AlertDialogTitle } from 'reka-ui'
import type { MakeActivePreview } from '../../lib/model'
import AppIcon from '../AppIcon.vue'

const props = defineProps<{ preview: MakeActivePreview | null; busy: boolean }>()
const emit = defineEmits<{ confirm: []; close: []; closed: [event: Event] }>()
const cli = computed(() => props.preview?.provider === 'codex' ? 'codex' : 'claude')
/** Lets a long email wrap after the @ instead of mid-word. */
const breakable = (text: string | null): string[] => text?.split(/(?<=@)/) ?? []

function update(open: boolean): void {
  if (!open && !props.busy) emit('close')
}

function escape(event: KeyboardEvent): void {
  event.preventDefault()
  event.stopPropagation()
  update(false)
}
</script>

<template>
  <AlertDialogRoot :open="preview !== null" @update:open="update">
    <AlertDialogPortal to=".popover">
      <AlertDialogOverlay class="modal-backdrop">
        <AlertDialogContent v-if="preview" class="confirm-dialog make-active-dialog" @escape-key-down="escape" @close-auto-focus="emit('closed', $event)">
          <AlertDialogTitle as="h2">Make <template v-for="(part, index) in breakable(preview.target)" :key="index"><wbr v-if="index">{{ part }}</template> active?</AlertDialogTitle>
          <AlertDialogDescription as="p">
            <code>{{ cli }}</code> will use <template v-for="(part, index) in breakable(preview.target)" :key="index"><wbr v-if="index">{{ part }}</template>.
            <template v-if="preview.kind === 'swap'"> <template v-for="(part, index) in breakable(preview.displaced)" :key="index"><wbr v-if="index">{{ part }}</template> moves to <code>{{ preview.folder }}</code>.</template>
            <template v-else> <code>{{ preview.folder }}</code> will be signed out.</template>
          </AlertDialogDescription>
          <p v-if="preview.running && preview.provider === 'claude'" class="banner switch-warning"><AppIcon name="alert" :size="14"/><span>Claude Code is running. Open sessions switch within a minute. Restart them to be sure.</span></p>
          <p class="beta-note"><span class="badge">Beta</span><span>Not yet tested enough on real machines.</span></p>
          <div class="dialog-actions">
            <AlertDialogCancel class="button" tabindex="0" :disabled="busy">Cancel</AlertDialogCancel>
            <button class="button button-primary" tabindex="0" :disabled="busy" @click="emit('confirm')">Make active</button>
          </div>
        </AlertDialogContent>
      </AlertDialogOverlay>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
