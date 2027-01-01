<script setup lang="ts">
import { computed, ref } from 'vue'
import type { Account, Settings, UsageWindow } from '../lib/model'
import { balanceLines, formatRemaining, groupWindows, idleAction, modelWindowSummary, paceText, providerName, quotaTone, relativeAge, remainingPercent, resetCountdown, resetGrantsText, resetPassedText, signedOutMessage, unreadSinceReset } from '../lib/format'
import { useAccountHistory } from '../lib/accountHistory'
import { useAccountStatus } from '../lib/accountStatus'
import { coversForecast, forecastPace, paceAt } from '../lib/pace'
import AppIcon from './AppIcon.vue'
import QuotaWindow from './QuotaWindow.vue'
import UsageHistory from './UsageHistory.vue'
import AppTooltip from './ui/AppTooltip.vue'
import CopyCommand from './ui/CopyCommand.vue'

const props = defineProps<{ account: Account; demo: boolean; settings: Settings; now: number; pinned: boolean; active?: boolean; busy: boolean; connectionError: string | null }>()
defineEmits<{ pin: []; refresh: [] }>()
const expanded = ref(false)
const historyOpen = ref(false)
const paceWindows = (): UsageWindow[] => props.account.snapshot?.windows.filter(window => window.scope === 'core') ?? []
const readAt = (): number => Date.parse(props.account.snapshot?.fetchedAt ?? '')
const { state: historyState, load: loadHistory } = useAccountHistory(() => props.account, () => props.demo, () => historyOpen.value,
  history => paceWindows().every(window => coversForecast(history.points, window, readAt())))
const forecasts = computed(() => {
  const points = historyState.value.kind === 'ready' ? historyState.value.history.points : []
  return new Map(paceWindows().map(window => [window.id, forecastPace(points, window, readAt())]))
})
const pace = (window: UsageWindow): { text: string; urgent: boolean } | null => {
  const forecast = forecasts.value.get(window.id)
  if (stale.value || !forecast) return null
  const current = paceAt(forecast, window, props.now)
  const text = paceText(current, props.now)
  return text ? { text, urgent: current.kind === 'runs-out' } : null
}
const { stale, retrying, refreshing, idle, plan } = useAccountStatus(props)
const idleHint = computed(() => props.connectionError ? null : idleAction(props.account))
const signedOut = computed(() => props.connectionError ? null : signedOutMessage(props.account))
const errorMessage = computed(() => props.connectionError ?? signedOut.value ?? props.account.error?.message)
const signInCommand = computed(() => props.connectionError ? null : props.account.error?.signInCommand ?? null)
const groups = computed(() => groupWindows(props.account.snapshot?.windows ?? []))
const extraWindows = computed(() => groups.value.more)
const spokenReset = (window: UsageWindow): string => resetCountdown(window.resetsAt, props.now).toLowerCase()
const unread = (window: UsageWindow): boolean => Boolean(props.account.snapshot && unreadSinceReset(window, props.account.snapshot.fetchedAt, props.now))
const resetGrants = computed(() => resetGrantsText(props.account.snapshot?.resetGrants, props.now))
const balances = computed(() => balanceLines(props.account.snapshot, props.now))
const hasDetails = computed(() => Boolean(props.account.snapshot) && (extraWindows.value.length > 0 || balances.value.length > 0))
const hasNotes = computed(() => Boolean(props.account.snapshot?.incomplete || retrying.value || stale.value))
const detailsLabel = computed(() => {
  const count = extraWindows.value.length
  if (count) return `${count} more ${count === 1 ? 'window' : 'windows'}`
  return props.account.snapshot?.balance ? 'Balance' : 'Extra usage'
})
</script>

<template>
  <article class="account-card group" tabindex="-1" :data-account-id="account.id" :class="{ 'account-stale': stale, 'account-refreshing': refreshing }" :aria-label="`${account.label}, ${providerName(account.provider)}`">
    <header class="row account-head">
      <span class="row-icon account-mark"><AppIcon :name="account.provider" :size="14" /></span>
      <div class="row-copy account-copy">
        <div class="account-title">
          <h2>{{ account.label }}</h2>
          <span v-if="plan" class="badge account-plan">{{ plan }}</span>
          <span v-if="active" class="badge badge-accent active-tag"><span class="dot dot-accent" />Active</span>
          <span v-if="stale && account.snapshot" class="badge stale-badge" :class="idle ? 'idle-badge' : 'badge-warning'">{{ idle ? 'Idle' : 'Last known' }}</span>
        </div>
        <p class="row-hint account-subline"><span class="account-email">{{ account.identity.email ?? providerName(account.provider) }}</span></p>
      </div>
      <AppTooltip :text="pinned ? 'Pinned to tray' : 'Show this account in tray'"><button class="icon-button icon-button-small pin-button" :aria-label="pinned ? `Unpin ${account.label} from tray` : `Pin ${account.label} to tray`" :disabled="busy" :aria-pressed="pinned" @click="$emit('pin')"><AppIcon name="pin" :size="14" /></button></AppTooltip>
    </header>

    <template v-if="account.snapshot">
      <div v-if="account.snapshot.windows.length" class="quota-list">
        <QuotaWindow v-for="window in groups.rows" :key="window.id" :window="window" :fetched-at="account.snapshot.fetchedAt" :now="now" :stale="stale" :pace="pace(window)" />
      </div>
      <p v-else class="inline-empty">No usage windows reported by {{ providerName(account.provider) }}.</p>
      <div v-if="groups.models.length || resetGrants" class="quota-chips">
        <ul v-if="groups.models.length" class="model-chips" aria-label="Model limits">
          <li v-for="window in groups.models" :key="window.id">
            <AppTooltip :text="modelWindowSummary(window, now, account.snapshot.fetchedAt)">
              <span v-if="unread(window)" class="model-chip model-chip-unread" tabindex="0" :aria-label="`${window.label} weekly: ${resetPassedText(window, now)}`">
                <span class="model-chip-name">{{ window.label }}</span>
                <span class="model-chip-value">–</span>
              </span>
              <span v-else class="model-chip" :class="quotaTone(window.usedPercent)" tabindex="0" role="progressbar" :aria-label="`${window.label} weekly remaining${stale ? ', last known' : ''}`" :aria-valuenow="remainingPercent(window.usedPercent)" :aria-valuemin="0" :aria-valuemax="100" :aria-valuetext="`${formatRemaining(window.usedPercent)} percent remaining, ${spokenReset(window)}${stale ? ', last known' : ''}`">
                <span class="model-chip-name">{{ window.label }}</span>
                <span class="model-chip-value">{{ formatRemaining(window.usedPercent) }}%</span>
              </span>
            </AppTooltip>
          </li>
        </ul>
        <p v-if="resetGrants" class="reset-grants">{{ resetGrants }}</p>
      </div>
      <div v-if="hasNotes" class="account-notes">
        <p v-if="account.snapshot.incomplete" class="account-note incomplete-note"><AppIcon name="alert" :size="13" /><span>Incomplete: some limits couldn’t be read.</span></p>
        <p v-if="retrying" class="account-note retry-note" role="status"><AppIcon name="refresh" :size="13" /><span>{{ retrying }}</span></p>
        <div v-if="idle" class="account-note"><AppIcon name="clock" :size="13" /><p class="idle-note">{{ idle }}. {{ idleHint }}</p></div>
        <div v-else-if="stale" class="account-note stale-note"><AppIcon name="alert" :size="13" /><p><span>Updated {{ relativeAge(account.snapshot.fetchedAt, now) }}. </span><span v-if="signedOut">{{ signedOut }}</span><template v-else>{{ errorMessage ?? 'Waiting for a fresh reading.' }}</template></p></div>
        <CopyCommand v-if="stale && signInCommand" class="sign-in-copy" :command="signInCommand" />
      </div>
    </template>

    <div v-else-if="refreshing" class="quota-loading" aria-label="Loading account usage" role="status">
      <div v-for="row in 2" :key="row" class="quota-skeleton"><span /><span /><span /><span /></div>
    </div>
    <div v-else class="account-error" :class="{ 'account-idle': idle }">
      <AppIcon :name="idle ? 'clock' : 'alert'" :size="13" />
      <div class="account-error-body">
        <p class="account-error-title">{{ idle ?? (errorMessage ? 'Usage unavailable' : 'Waiting for usage') }}</p>
        <p class="account-error-text">{{ idleHint ?? errorMessage ?? 'Refresh to read this account’s usage.' }}</p>
        <CopyCommand v-if="signInCommand" :command="signInCommand" />
        <div class="account-error-actions">
          <button class="button button-small" :disabled="busy" @click="$emit('refresh')"><AppIcon name="refresh" :size="12" />{{ idle ? 'Check again' : 'Try again' }}</button>
        </div>
      </div>
    </div>

    <footer class="account-foot">
      <button class="text-button details-toggle history-toggle" :aria-expanded="historyOpen" :aria-controls="`history-${account.id}`" @click="historyOpen = !historyOpen"><span>{{ historyOpen ? 'Hide history' : 'History' }}</span><AppIcon name="chevron" :size="13" :class="{ rotated: historyOpen }" /></button>
      <button v-if="hasDetails" class="text-button details-toggle" :aria-expanded="expanded" :aria-controls="`details-${account.id}`" @click="expanded = !expanded"><span>{{ expanded ? 'Show less' : detailsLabel }}</span><AppIcon name="chevron" :size="13" :class="{ rotated: expanded }" /></button>
    </footer>
    <div v-if="expanded && hasDetails && account.snapshot" :id="`details-${account.id}`" class="account-panel account-details">
      <div v-if="extraWindows.length" class="quota-extra">
        <QuotaWindow v-for="window in extraWindows" :key="window.id" :window="window" :fetched-at="account.snapshot.fetchedAt" :now="now" :stale="stale" :pace="pace(window)" />
      </div>
      <div v-if="balances.length" class="balance-lines">
        <p v-for="line in balances" :key="line.label" class="balance-line" :class="{ 'balance-warn': line.warn }"><span class="balance-label">{{ line.label }}</span> <span class="balance-value">{{ line.value }}</span></p>
      </div>
    </div>
    <div v-if="historyOpen" class="account-panel account-history">
      <UsageHistory :id="`history-${account.id}`" :account="account" :state="historyState" :now="now" @retry="loadHistory" />
    </div>
  </article>
</template>
