<script setup lang="ts">
import { computed } from 'vue'
import type { Account, Settings, UsageWindow } from '../lib/model'
import { coreSummary, formatRemaining, idleStatusShort, providerName, quotaTone, relativeAge, resetClock, resetIn, resetPassedText, unreadSinceReset } from '../lib/format'
import { useAccountStatus } from '../lib/accountStatus'
import AppIcon from './AppIcon.vue'

const props = defineProps<{ account: Account; settings: Settings; now: number; pinned: boolean; expanded: boolean; connectionError: string | null; controls: string }>()
const emit = defineEmits<{ toggle: [] }>()

const { stale, retrying, refreshing, idle, plan } = useAccountStatus(props)
const unread = (window: UsageWindow | null): boolean => Boolean(window && props.account.snapshot && unreadSinceReset(window, props.account.snapshot.fetchedAt, props.now))
const summary = computed(() => {
  const windows = props.account.snapshot?.windows ?? []
  return { ...coreSummary(windows), limiting: coreSummary(windows.filter(window => !unread(window))).limiting }
})
const hasValues = computed(() => Boolean(props.account.snapshot && (summary.value.session || summary.value.weekly)))
const reset = computed(() => summary.value.limiting ? resetIn(summary.value.limiting.resetsAt, props.now) : null)
const status = computed(() => {
  const error = props.account.error
  if (!props.account.snapshot) {
    if (refreshing.value) return 'Checking'
    if (idle.value) return idle.value
    if (!props.connectionError && error?.kind === 'signedOut') return 'Signed out'
    return props.connectionError || error ? 'Unavailable' : 'Waiting'
  }
  if (idle.value) return idle.value
  if (stale.value) return !props.connectionError && error?.kind === 'signedOut' ? 'Signed out' : 'Last known'
  if (retrying.value) return 'Retrying'
  return props.account.snapshot.incomplete ? 'Incomplete' : null
})
/** Same tones as the card: only an unusable or untrusted reading warns; checking, retrying, idle and incomplete stay quiet. */
const urgent = computed(() => status.value === 'Last known' || status.value === 'Signed out' || status.value === 'Unavailable')
const shownStatus = computed(() => status.value === idle.value ? idleStatusShort(props.account, props.now) : status.value)
const age = computed(() => status.value === 'Last known' && props.account.snapshot ? relativeAge(props.account.snapshot.fetchedAt, props.now) : null)
const tone = (window: UsageWindow | null) => unread(window) ? { 'compact-unread': true } : { ...quotaTone(window?.usedPercent ?? 0), limiting: window !== null && window === summary.value.limiting }
const value = (window: UsageWindow | null): string => window && !unread(window) ? `${formatRemaining(window.usedPercent)}%` : '–'
const passed = (window: UsageWindow | null): string | undefined => window && unread(window) ? resetPassedText(window, props.now) : undefined
const spoken = (name: string, window: UsageWindow): string => unread(window) ? `${name} ${resetPassedText(window, props.now).toLowerCase()}` : `${name} ${formatRemaining(window.usedPercent)} percent left`
const limitingName = computed(() => summary.value.limiting === summary.value.session ? 'session' : 'weekly')
const resetLabel = computed(() => {
  if (!reset.value) return null
  if (reset.value === 'Pending') return `${limitingName.value} reset pending`
  const clock = resetClock(summary.value.limiting?.resetsAt ?? null, props.now)
  return `${limitingName.value} resets in ${reset.value}${clock ? `, ${clock}` : ''}`
})
const label = computed(() => {
  const parts = [`${props.account.label}, ${providerName(props.account.provider)}`]
  if (props.account.identity.email) parts.push(props.account.identity.email)
  if (hasValues.value) {
    if (summary.value.session) parts.push(spoken('session', summary.value.session))
    if (summary.value.weekly) parts.push(spoken('weekly', summary.value.weekly))
    if (resetLabel.value) parts.push(resetLabel.value)
  }
  if (status.value) parts.push(status.value.toLowerCase())
  if (props.pinned) parts.push('pinned to tray')
  return parts.join(', ')
})

function onKeydown(event: KeyboardEvent): void {
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return
  if (event.key !== (props.expanded ? 'ArrowLeft' : 'ArrowRight')) return
  event.preventDefault()
  emit('toggle')
}
</script>

<template>
  <button class="compact-row" :class="{ 'account-stale': stale, 'account-refreshing': refreshing, 'no-values': !hasValues, expanded }" :aria-expanded="expanded" :aria-controls="controls" :aria-label="label" @click="emit('toggle')" @keydown="onKeydown">
    <span class="row-icon compact-mark"><AppIcon :name="account.provider" :size="14"/></span>
    <span class="compact-identity">
      <span class="compact-name"><span class="compact-label">{{ account.label }}</span><AppIcon v-if="pinned" name="pin" :size="11" class="compact-pin"/></span>
      <span v-if="status" class="compact-hint"><span class="compact-status" :class="{ 'compact-status-quiet': !urgent }" :title="retrying ?? idle ?? undefined">{{ shownStatus }}</span><span v-if="age" class="compact-age"> · {{ age }}</span></span>
      <span v-else class="compact-hint compact-plan">{{ providerName(account.provider) }}<template v-if="plan"> · {{ plan }}</template></span>
    </span>
    <template v-if="hasValues">
      <span class="compact-value" :class="tone(summary.session)" :title="passed(summary.session)">{{ value(summary.session) }}</span>
      <span class="compact-value" :class="tone(summary.weekly)" :title="passed(summary.weekly)">{{ value(summary.weekly) }}</span>
      <span class="compact-reset">{{ reset ?? '–' }}</span>
    </template>
    <template v-else><span v-for="column in 3" :key="column" class="compact-blank" :class="{ 'compact-blank-reset': column === 3 }"><span v-if="refreshing" class="compact-skeleton"/><template v-else>–</template></span></template>
    <AppIcon name="chevron" :size="13" class="compact-chevron" :class="{ rotated: expanded }"/>
  </button>
</template>
