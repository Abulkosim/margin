<script setup lang="ts">
import { computed, ref } from 'vue'
import { timeOfDay } from '../../lib/format'
import { burnThresholds, type Settings } from '../../lib/model'
import { notificationFailureText, notificationHelp, testSentText } from '../../lib/notifications'
import { isMac, platform } from '../../lib/platform'
import AppIcon from '../AppIcon.vue'
import AppSwitch from '../ui/AppSwitch.vue'

const props = defineProps<{ settings: Settings; busy: boolean; failedAt: string | null; sendTest: () => Promise<boolean> }>()
const emit = defineEmits<{ change: [patch: Partial<Settings>] }>()
const presets = [50, 80, 90, 95, 100]
const choices = computed(() => [...new Set([...presets, ...props.settings.thresholds])].sort((a, b) => a - b))
const systemSettings = isMac ? 'System Settings' : 'Windows Settings'
const help = notificationHelp(platform)
const sentAt = ref<number | null>(null)
const digestTime = timeOfDay(new Date(2026, 0, 5, 9, 0))
const blocked = computed(() => props.settings.notifications && props.settings.notificationPermission === 'denied')

const remaining = (threshold: number): number => 100 - threshold

function selected(threshold: number): boolean {
  return props.settings.thresholds.includes(threshold)
}

function locked(threshold: number): boolean {
  return selected(threshold) && props.settings.thresholds.length === 1
}

function toggle(threshold: number): void {
  if (locked(threshold)) return
  const thresholds = selected(threshold)
    ? props.settings.thresholds.filter(value => value !== threshold)
    : [...props.settings.thresholds, threshold].sort((a, b) => a - b)
  emit('change', { thresholds })
}

async function test(): Promise<void> {
  sentAt.value = await props.sendTest() ? Date.now() : null
}

const onlyOne = computed(() => props.settings.notifications && props.settings.thresholds.length === 1)

function setBurnThreshold(burnThreshold: Settings['burnThreshold']): void {
  if (burnThreshold !== props.settings.burnThreshold) emit('change', { burnThreshold })
}
</script>

<template>
  <section class="section settings-section">
    <div class="section-head"><h2 class="section-label">Notifications</h2></div>
    <p v-if="blocked" class="banner notification-permission" role="status"><AppIcon name="alert" :size="14"/><span>Notifications are off in {{ systemSettings }}.</span></p>
    <div class="group">
      <div class="row settings-row">
        <div class="row-copy"><div id="notification-label" class="row-title">Usage alerts</div><p class="row-hint">When a limit drops to one of the levels below.</p></div>
        <AppSwitch :model-value="settings.notifications" aria-labelledby="notification-label" :disabled="busy" @update:model-value="emit('change', { notifications: $event })"/>
      </div>
      <div class="row settings-row threshold-options" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="threshold-label" class="row-title">Notify at</div></div>
        <div class="threshold-set">
          <div class="segmented" role="group" aria-labelledby="threshold-label"><button v-for="threshold in choices" :key="threshold" type="button" class="threshold-chip" :class="{ 'is-locked': onlyOne && locked(threshold) }" :aria-pressed="selected(threshold)" :aria-label="`Notify at ${remaining(threshold)}% left`" :disabled="busy || !settings.notifications || locked(threshold)" @click="toggle(threshold)">{{ remaining(threshold) }}%</button></div>
          <span class="threshold-unit">left</span>
        </div>
        <p v-if="onlyOne" class="row-hint threshold-hint">One level always stays on.</p>
      </div>
      <div class="row settings-row pace-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="pace-alert-label" class="row-title">Run-out warnings</div><p class="row-hint">When a limit is on pace to run out before it resets.</p></div>
        <AppSwitch :model-value="settings.paceAlerts" aria-labelledby="pace-alert-label" :disabled="busy || !settings.notifications" @update:model-value="emit('change', { paceAlerts: $event })"/>
      </div>
      <div class="row settings-row stale-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="stale-alert-label" class="row-title">Not updating alerts</div><p class="row-hint">When an account can’t be read for 30 minutes. Connection errors count only while another provider’s account still updates.</p></div>
        <AppSwitch :model-value="settings.staleAlerts" aria-labelledby="stale-alert-label" :disabled="busy || !settings.notifications" @update:model-value="emit('change', { staleAlerts: $event })"/>
      </div>
      <div class="row settings-row reset-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="reset-alert-label" class="row-title">Reset alerts</div><p class="row-hint">Session and weekly, after a usage alert.</p></div>
        <AppSwitch :model-value="settings.notifyOnReset" aria-labelledby="reset-alert-label" :disabled="busy || !settings.notifications" @update:model-value="emit('change', { notifyOnReset: $event })"/>
      </div>
      <div class="row settings-row burn-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="burn-alert-label" class="row-title">Fast usage alerts</div><p class="row-hint">When a limit uses {{ settings.burnThreshold }}% or more within an hour.</p></div>
        <AppSwitch :model-value="settings.burnAlerts" aria-labelledby="burn-alert-label" :disabled="busy || !settings.notifications" @update:model-value="emit('change', { burnAlerts: $event })"/>
      </div>
      <div v-if="settings.burnAlerts" class="row settings-row burn-threshold-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div class="row-title">Fast usage threshold</div></div>
        <div class="segmented burn-options" role="group" aria-label="Fast usage threshold"><button v-for="value in burnThresholds" :key="value" type="button" class="threshold-chip" :aria-pressed="settings.burnThreshold === value" :aria-label="`${value}% within an hour`" :disabled="busy || !settings.notifications" @click="setBurnThreshold(value)">{{ value }}%</button></div>
      </div>
      <div class="row settings-row digest-row" :class="{ 'is-disabled': !settings.notifications }">
        <div class="row-copy"><div id="digest-label" class="row-title">Weekly digest</div><p class="row-hint">Mondays at {{ digestTime }}: last week’s peaks and limit hits.</p></div>
        <AppSwitch :model-value="settings.weeklyDigest" aria-labelledby="digest-label" :disabled="busy || !settings.notifications" @update:model-value="emit('change', { weeklyDigest: $event })"/>
      </div>
      <div class="row settings-row test-row">
        <div class="row-copy">
          <div class="row-title">Test notification</div>
          <p v-if="failedAt" class="row-hint row-result is-danger notification-blocked" role="alert"><AppIcon name="alert" :size="13"/><span>{{ notificationFailureText(failedAt, Date.now()) }}</span></p>
          <p v-else-if="sentAt" class="row-hint notification-sent" role="status">{{ testSentText(sentAt, Date.now()) }}</p>
        </div>
        <button class="button" aria-label="Send test notification" :disabled="busy" @click="test">Send test</button>
      </div>
    </div>
    <p class="settings-caption notification-help">{{ help }}</p>
  </section>
</template>
