<script setup lang="ts">
import { computed } from 'vue'
import { formatRemaining, fullDateTime, quotaTone, remainingPercent, resetClock, resetCountdown, resetPassedText, unreadSinceReset } from '../lib/format'
import type { UsageWindow } from '../lib/model'
import AppTooltip from './ui/AppTooltip.vue'

const props = defineProps<{ window: UsageWindow; fetchedAt: string; now: number; stale: boolean; pace?: { text: string; urgent: boolean } | null }>()
const unread = computed(() => unreadSinceReset(props.window, props.fetchedAt, props.now))
const clock = computed(() => resetClock(props.window.resetsAt, props.now))
const resetTooltip = computed(() => fullDateTime(props.window.resetsAt))
const tone = computed(() => quotaTone(props.window.usedPercent))
const meterTone = computed(() => tone.value['quota-empty'] ? 'meter-danger' : tone.value['quota-low'] ? 'meter-warning' : null)
</script>

<template>
  <div v-if="unread" class="quota-window quota-unread">
    <span class="quota-label">{{ window.label }}</span>
    <div class="meter quota-track" aria-hidden="true" />
    <span class="quota-blank" aria-hidden="true">–</span>
    <div class="quota-meta">
      <AppTooltip :text="resetTooltip"><span class="quota-reset">{{ resetPassedText(window, now) }}</span></AppTooltip>
    </div>
  </div>
  <div v-else class="quota-window" :class="tone">
    <span class="quota-label">{{ window.label }}</span>
    <div class="meter quota-track" :class="meterTone" role="progressbar" :aria-label="`${window.label} remaining${stale ? ', last known' : ''}`" :aria-valuenow="remainingPercent(window.usedPercent)" :aria-valuemin="0" :aria-valuemax="100" :aria-valuetext="`${formatRemaining(window.usedPercent)} percent remaining${stale ? ', last known' : ''}`">
      <span class="quota-fill" :style="{ width: `${remainingPercent(window.usedPercent)}%` }" />
    </div>
    <span class="quota-value">{{ formatRemaining(window.usedPercent) }}<small>%</small></span>
    <div class="quota-meta">
      <AppTooltip :text="resetTooltip"><span class="quota-reset">{{ resetCountdown(window.resetsAt, now) }}<span v-if="clock" class="quota-reset-at"> · {{ clock }}</span></span></AppTooltip>
      <span v-if="pace" class="quota-pace" :class="{ 'quota-pace-urgent': pace.urgent }">{{ pace.text }}</span>
    </div>
  </div>
</template>
