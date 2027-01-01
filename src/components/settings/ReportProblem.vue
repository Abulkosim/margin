<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { version } from '../../../package.json'
import type { ProblemReport } from '../../lib/report'
import AppIcon from '../AppIcon.vue'

const props = defineProps<{ busy: boolean; preview: (version: string) => Promise<ProblemReport | null>; open: () => Promise<boolean> }>()
const report = ref<ProblemReport | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const preview = ref<HTMLElement | null>(null)
const openButton = ref<HTMLButtonElement | null>(null)

async function review(): Promise<void> {
  report.value = await props.preview(version)
  if (!report.value) return
  await nextTick()
  preview.value?.scrollIntoView?.({ block: 'nearest' })
  openButton.value?.focus({ preventScroll: true })
}

async function close(): Promise<void> {
  report.value = null
  await nextTick()
  trigger.value?.focus()
}

async function send(): Promise<void> {
  if (await props.open()) await close()
}
</script>

<template>
  <section class="section settings-section" aria-labelledby="support-title">
    <div class="section-head"><h2 id="support-title" class="section-label">Support</h2></div>
    <div class="group">
      <div v-if="!report" class="row settings-row report-row">
        <div class="row-copy"><div class="row-title">Problem report</div><p class="row-hint">Review the details, then open an issue.</p></div>
        <button ref="trigger" class="button" :disabled="busy" @click="review">Report a problem</button>
      </div>
      <div v-else ref="preview" class="report-preview" role="group" aria-label="Report preview">
        <p class="row-hint">Opening the page sends these details to GitHub. They become public only if you submit the issue.</p>
        <dl class="report-fields">
          <div><dt>Margin version</dt><dd>{{ report.version }}</dd></div>
          <div><dt>Operating system</dt><dd>{{ report.system }}</dd></div>
          <div class="report-diagnostics"><dt>Diagnostics</dt><dd class="mono" data-testid="report-diagnostics">{{ report.diagnostics }}</dd></div>
        </dl>
        <p class="row-hint">Emails, account names, folder paths, tokens, and error messages are left out.</p>
        <div class="report-actions">
          <button class="button" :disabled="busy" @click="close">Cancel</button>
          <button ref="openButton" class="button button-primary" :disabled="busy" @click="send">Open GitHub issue<AppIcon name="external" :size="13"/></button>
        </div>
      </div>
    </div>
  </section>
</template>
