<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch, watchEffect } from 'vue'
import { z } from 'zod'
import { TooltipProvider } from 'reka-ui'
import AppTooltip from './components/ui/AppTooltip.vue'
import AccountCard from './components/AccountCard.vue'
import AccountRow from './components/AccountRow.vue'
import AppIcon from './components/AppIcon.vue'
import SettingsPanel from './components/SettingsPanel.vue'
import StartAtLoginPrompt from './components/StartAtLoginPrompt.vue'
import { accountIsStale, orderAccounts, relativeAge, tokenExpired } from './lib/format'
import { useMargin } from './lib/margin'
import { isWindows, platform } from './lib/platform'
import { offersStartAtLogin } from './lib/startup'
import { invoke, useTauriEvent } from './lib/tauri'
import { useUpdater } from './lib/updater'
import { createDemoUpdateState } from './lib/demo'
import { liveRestoreOffer, popoverShownSchema, type Account, type AccountId, type Provider, type Settings } from './lib/model'

const { state, loading, connectionError, pending, message, now, demo, desktop, refresh, sendTestNotification, discover, restoreIgnored, chooseFolder, addAccount, removeAccount, renameAccount, saveSettings, resetStore, hideWindow, previewMakeActive, makeActive, restoreSwitchBackup, dismissSwitchRestore, installWarning, previewProblemReport, openProblemReport, holdToast } = useMargin()
const updater = useUpdater({ demo, desktop, initial: demo ? createDemoUpdateState(new URLSearchParams(location.search).get('state')) : undefined })
const popoverPlacementSchema = z.object({ revision: z.number().int().nonnegative(), arrowX: z.number().finite().nullable() })
const popoverPlacement = ref<z.infer<typeof popoverPlacementSchema>>({ revision: 0, arrowX: null })
const viewportWidth = ref(window.innerWidth)
const nativeArrowX = computed(() => {
  const x = popoverPlacement.value.arrowX
  if (!desktop || demo || isWindows || x === null) return null
  return x >= 26 && x <= viewportWidth.value - 26 ? x : null
})
const nativeArrowStyle = computed(() => nativeArrowX.value === null ? undefined : { left: `${nativeArrowX.value - 6}px` })
const page = ref<'overview' | 'settings'>('overview')
const settingsTab = ref<'general' | 'accounts'>('general')
const filter = ref<'all' | Provider>('all')
const media = window.matchMedia('(prefers-color-scheme: dark)')
const systemDark = ref(media.matches)
const dark = computed(() => state.value.settings.theme === 'dark' || (state.value.settings.theme === 'system' && systemDark.value))
const busy = computed(() => pending.value !== null)
const refreshing = computed(() => (!connectionError.value && state.value.refreshing) || pending.value === 'refresh_accounts' || pending.value === 'discover_accounts' || pending.value === 'restore_ignored_accounts')
const accountOrder = ref<AccountId[]>([])
const orderedAccounts = computed(() => {
  const position = new Map(accountOrder.value.map((id, index) => [id, index]))
  return state.value.accounts
    .map((account, index) => ({ account, rank: position.get(account.id) ?? accountOrder.value.length + index }))
    .sort((a, b) => a.rank - b.rank)
    .map(entry => entry.account)
})
const visibleAccounts = computed(() => orderedAccounts.value.filter(account => filter.value === 'all' || account.provider === filter.value))
const needsAttention = (account: Account): boolean => accountIsStale(account, state.value.settings, now.value, Boolean(connectionError.value)) && (Boolean(connectionError.value) || !tokenExpired(account))
const staleCount = computed(() => state.value.accounts.filter(needsAttention).length)
const counts = computed(() => ({ all: state.value.accounts.length, claude: state.value.accounts.filter(account => account.provider === 'claude').length, codex: state.value.accounts.filter(account => account.provider === 'codex').length }))
const showFilters = computed(() => counts.value.claude > 0 && counts.value.codex > 0)
const filterOptions: { id: 'all' | Provider; label: string }[] = [{ id: 'all', label: 'All' }, { id: 'claude', label: 'Claude' }, { id: 'codex', label: 'Codex' }]
const compact = computed(() => state.value.settings.overviewLayout === 'compact')
const expandedId = ref<AccountId | null>(null)
const isActive = (account: Account): boolean => state.value.switching.activeAccountIds.includes(account.id)
const isPinned = (account: Account): boolean => state.value.settings.trayMode === 'pinned' && state.value.settings.pinnedAccountId === account.id
const fitsContent = computed(() => page.value === 'overview' && !loading.value && state.value.accounts.length > 0)
const showStartPrompt = computed(() => offersStartAtLogin(state.value, loading.value, Boolean(connectionError.value)))
const shell = ref<HTMLElement | null>(null)
const popover = ref<HTMLElement | null>(null)
const scroller = ref<HTMLElement | null>(null)
const accountList = ref<HTMLElement | null>(null)
const fullHeight = 660
const fitHeight = ref(0)
let fitFrame = 0
let fitObserver: ResizeObserver | undefined
let destroyed = false
const latestFetch = computed(() => {
  const timestamps = state.value.accounts.flatMap(account => account.snapshot ? [account.snapshot.fetchedAt] : [])
  return timestamps.sort((a, b) => Date.parse(b) - Date.parse(a)).at(0)
})
const modifierKey = isWindows ? 'Ctrl' : '⌘'
const showsAttention = computed(() => !refreshing.value && !connectionError.value && staleCount.value > 0)
const statusTone = computed(() => {
  if (loading.value || refreshing.value) return 'working'
  if (connectionError.value || staleCount.value) return 'warning'
  return latestFetch.value ? 'current' : 'idle'
})
const statusDot = computed(() => ({ working: 'dot-pulse', warning: 'dot-warning', current: 'dot-accent', idle: 'dot-hollow' })[statusTone.value])
const status = computed(() => {
  if (loading.value) return 'Reading accounts'
  if (refreshing.value) return 'Checking usage'
  if (connectionError.value) return 'Connection interrupted'
  if (staleCount.value) return `${staleCount.value} ${staleCount.value === 1 ? 'account needs' : 'accounts need'} attention`
  if (latestFetch.value) return `Updated ${relativeAge(latestFetch.value, now.value)}`
  return state.value.accounts.length ? 'Waiting for usage' : 'No accounts connected'
})

function sortAccounts(): void {
  accountOrder.value = orderAccounts(state.value.accounts, state.value.settings, now.value, Boolean(connectionError.value)).map(account => account.id)
}

watch(() => state.value.accounts.map(account => account.id).join('\n'), sortAccounts, { immediate: true })
watch(() => state.value.settings.accountOrder, sortAccounts)
watch(loading, value => { if (!value) sortAccounts() })

watch(counts, value => {
  if (filter.value !== 'all' && (!value.claude || !value.codex)) filter.value = 'all'
})

watchEffect(() => {
  document.documentElement.dataset.theme = dark.value ? 'dark' : 'light'
  document.documentElement.dataset.platform = platform
  document.documentElement.style.colorScheme = dark.value ? 'dark' : 'light'
})

function toggleExpanded(id: AccountId): void {
  expandedId.value = expandedId.value === id ? null : id
}

function measureFit(): void {
  fitFrame = 0
  let height = fullHeight
  if (fitsContent.value && shell.value && popover.value && scroller.value) {
    const style = getComputedStyle(shell.value)
    height = Math.ceil(parseFloat(style.paddingTop) + parseFloat(style.paddingBottom) + popover.value.offsetHeight - scroller.value.clientHeight + scroller.value.scrollHeight)
  }
  height = Math.min(height, fullHeight)
  if (height === fitHeight.value) return
  fitHeight.value = height
  if (desktop && !demo) invoke('fit_popover', { height }).catch(() => {})
}

function scheduleFit(): void {
  if (!fitFrame) fitFrame = requestAnimationFrame(measureFit)
}

function observeFit(): void {
  fitObserver?.disconnect()
  for (const element of [popover.value, accountList.value]) if (element) fitObserver?.observe(element)
  scheduleFit()
}

watch([fitsContent, compact, () => state.value.accounts.length, showStartPrompt, installWarning], () => { void nextTick(observeFit) })
watch(compact, () => { expandedId.value = null })

let settingsRequestedAt = Number.NEGATIVE_INFINITY
let pickingFolder = false
let folderPickEndedAt = Number.NEGATIVE_INFINITY

async function pickFolder(provider: Provider): Promise<string | null> {
  pickingFolder = true
  try {
    return await chooseFolder(provider)
  } finally {
    pickingFolder = false
    folderPickEndedAt = Date.now()
  }
}

function onPopoverShown(payload: unknown): void {
  const result = popoverShownSchema.safeParse(payload)
  if (!result.success) return
  const { hiddenForMs } = result.data
  if (hiddenForMs !== null && hiddenForMs < 60_000) return
  if (pickingFolder || (hiddenForMs !== null && Date.now() - folderPickEndedAt < hiddenForMs + 1000)) return
  now.value = Date.now()
  sortAccounts()
  expandedId.value = null
  if (performance.now() - settingsRequestedAt > 1000) page.value = 'overview'
  void nextTick(() => scroller.value?.scrollTo({ top: 0 }))
}

async function showAttention(): Promise<void> {
  const target = orderedAccounts.value.find(needsAttention)
  if (!target) return
  if (filter.value !== 'all' && filter.value !== target.provider) filter.value = 'all'
  if (compact.value) expandedId.value = target.id
  await nextTick()
  const id = CSS.escape(target.id)
  const element = accountList.value?.querySelector<HTMLElement>(compact.value ? `.compact-row[aria-controls="account-${id}"]` : `.account-card[data-account-id="${id}"]`)
  if (!element) return
  const smooth = !window.matchMedia('(prefers-reduced-motion: reduce)').matches
  ;(element.closest('li') ?? element).scrollIntoView({ block: 'nearest', behavior: smooth ? 'smooth' : 'auto' })
  element.focus({ preventScroll: true })
}

function moveRowFocus(event: KeyboardEvent): void {
  const target = event.target
  if (!(target instanceof HTMLElement) || !target.classList.contains('compact-row')) return
  const rows = [...(accountList.value?.querySelectorAll<HTMLElement>('.compact-row') ?? [])]
  const index = rows.indexOf(target)
  const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: rows.length - 1 }[event.key]
  const row = next === undefined ? undefined : rows[next]
  if (!row) return
  event.preventDefault()
  row.focus()
}

async function setLayout(layout: Settings['overviewLayout']): Promise<void> {
  if (state.value.settings.overviewLayout !== layout) await saveSettings({ ...state.value.settings, overviewLayout: layout })
}

async function answerStartPrompt(autostart: boolean): Promise<void> {
  await saveSettings({ ...state.value.settings, autostart, autostartPromptDismissed: true })
}

function openSettings(tab: 'general' | 'accounts' = 'general'): void {
  settingsTab.value = tab
  page.value = 'settings'
}

async function togglePin(account: Account): Promise<void> {
  const pinned = state.value.settings.trayMode === 'pinned' && state.value.settings.pinnedAccountId === account.id
  await saveSettings({ ...state.value.settings, trayMode: pinned ? 'lowest' : 'pinned', pinnedAccountId: pinned ? null : account.id })
}

const toastRoles = ['status', 'alert'] as const
const toastRegion = ref<HTMLElement | null>(null)
let toastHovered = false
let toastFocused = false

function syncToastHold(): void { holdToast(toastHovered || toastFocused) }

function onToastFocusOut(event: FocusEvent): void {
  toastFocused = event.relatedTarget instanceof Node && Boolean(toastRegion.value?.contains(event.relatedTarget))
  syncToastHold()
}

watch(message, () => {
  void nextTick(() => {
    const region = toastRegion.value
    toastHovered = Boolean(region?.matches(':hover'))
    toastFocused = Boolean(region?.contains(document.activeElement))
    syncToastHold()
  })
})

function syncSystemTheme(event: MediaQueryListEvent): void { systemDark.value = event.matches }
function syncViewportWidth(): void { viewportWidth.value = window.innerWidth }

function acceptPopoverPlacement(payload: unknown): void {
  if (destroyed) return
  const result = popoverPlacementSchema.safeParse(payload)
  if (!result.success) {
    popoverPlacement.value = { ...popoverPlacement.value, arrowX: null }
    return
  }
  if (result.data.revision >= popoverPlacement.value.revision) popoverPlacement.value = result.data
}

const listenToPlacement = useTauriEvent('popover_placement_changed', acceptPopoverPlacement)
const listenToOpenSettings = useTauriEvent('open_settings', () => { settingsRequestedAt = performance.now(); openSettings() })
const listenToPopoverShown = useTauriEvent('popover_shown', payload => onPopoverShown(payload))

async function connectPopoverPlacement(): Promise<void> {
  try {
    await listenToPlacement()
    if (destroyed) return
    acceptPopoverPlacement(await invoke('get_popover_placement'))
  } catch {
    if (!destroyed) popoverPlacement.value = { ...popoverPlacement.value, arrowX: null }
  }
}

function onKeydown(event: KeyboardEvent): void {
  if (event.defaultPrevented) return
  if (document.querySelector('[role="alertdialog"]')) {
    if ((event.metaKey || event.ctrlKey) && [',', 'r', '1', '2'].includes(event.key.toLowerCase())) event.preventDefault()
    return
  }
  if (event.key === 'Escape') {
    if (page.value === 'settings') page.value = 'overview'
    else void hideWindow()
  }
  if ((event.metaKey || event.ctrlKey) && event.key === ',') { event.preventDefault(); openSettings() }
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'r') { event.preventDefault(); void refresh() }
  if ((event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey && (event.key === '1' || event.key === '2')) {
    event.preventDefault()
    void setLayout(event.key === '1' ? 'cards' : 'compact')
  }
}

onMounted(async () => {
  media.addEventListener('change', syncSystemTheme)
  window.addEventListener('keydown', onKeydown)
  window.addEventListener('resize', syncViewportWidth)
  if (typeof ResizeObserver === 'function') fitObserver = new ResizeObserver(scheduleFit)
  observeFit()
  if (!desktop || demo) return
  void connectPopoverPlacement()
  try { await listenToOpenSettings() } catch { }
  try { await listenToPopoverShown() } catch { }
})
onUnmounted(() => {
  destroyed = true
  fitObserver?.disconnect()
  cancelAnimationFrame(fitFrame)
  media.removeEventListener('change', syncSystemTheme)
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('resize', syncViewportWidth)
})
</script>

<template>
  <TooltipProvider :delay-duration="350">
  <div class="preview-stage" :class="{ 'desktop-stage': desktop && !demo }">
    <main v-if="!desktop && !demo" class="popover empty desktop-gate">
      <span class="empty-glyph"><AppIcon name="margin" :size="18"/></span>
      <h1>Margin is a desktop app</h1>
      <p>It shows Claude and Codex limits and reset times in the macOS menu bar or Windows system tray.</p>
      <div class="gate-actions">
        <a class="button button-primary button-large" href="https://github.com/Abulkosim/margin/releases" target="_blank" rel="noopener noreferrer">Download Margin<AppIcon name="external" :size="13"/></a>
        <a class="text-button" href="?demo=1">Preview with sample data<AppIcon name="chevron-right" :size="13"/></a>
      </div>
      <p class="gate-note">Reads CLI sign-ins. Changes them only when you ask.</p>
    </main>

    <div v-else ref="shell" class="app-shell" :class="{ 'is-preview': demo, 'fit-content': fitsContent }" :data-fit-height="fitHeight">
      <div v-if="demo || nativeArrowX !== null" class="popover-arrow" :style="demo ? undefined : nativeArrowStyle" aria-hidden="true"/>
      <div ref="popover" class="popover">
        <div v-if="state.recovery" class="banner notice-banner" role="alert">
          <AppIcon name="alert" :size="14"/>
          <div class="banner-copy">
            <p>Settings file couldn’t be read. Reset keeps a backup next to it.</p>
            <p v-if="state.notice" class="recovery-detail">{{ state.notice }}</p>
            <button class="button button-small" :disabled="busy" @click="resetStore">Back up and reset settings</button>
          </div>
        </div>
        <div v-else-if="state.notice" class="banner notice-banner" role="alert"><AppIcon name="alert" :size="14"/><span>{{ state.notice }}</span></div>
        <template v-if="page === 'overview'">
          <header class="popover-header app-header">
            <h1 :class="showFilters ? 'sr-only' : 'popover-title overview-title'">Usage remaining</h1>
            <div v-if="showFilters" class="tabs account-filters" role="group" aria-label="Filter by provider">
              <button v-for="option in filterOptions" :key="option.id" :aria-pressed="filter === option.id" @click="filter = option.id">{{ option.label }} <span class="count">{{ counts[option.id] }}</span></button>
            </div>
            <span class="spacer"/>
            <AppTooltip :text="refreshing ? 'Checking usage' : 'Refresh usage'" :keys="refreshing ? undefined : [modifierKey, 'R']"><button class="icon-button" aria-label="Refresh usage" :disabled="busy || refreshing" @click="refresh"><AppIcon name="refresh" :size="16"/></button></AppTooltip>
            <AppTooltip :text="updater.available.value ? 'Settings · update available' : 'Settings'" :keys="[modifierKey, ',']"><button class="icon-button settings-button" :aria-label="updater.available.value ? 'Settings, update available' : 'Open settings'" @click="openSettings()"><AppIcon name="settings" :size="16"/><span v-if="updater.available.value" class="update-dot" aria-hidden="true"/></button></AppTooltip>
          </header>

          <main ref="scroller" class="accounts-scroll" :class="{ 'empty-scroll': !state.accounts.length }" aria-label="Account usage">
            <div v-if="loading" class="loading-list" role="status" aria-label="Loading accounts">
              <div v-for="index in 2" :key="index" class="group loading-group" aria-hidden="true">
                <div class="row loading-head"><span class="bone bone-tile"/><div class="row-copy"><span class="bone bone-title"/><span class="bone bone-hint"/></div></div>
                <div class="loading-quotas"><div v-for="line in 2" :key="line" class="loading-quota"><span class="bone bone-label"/><span class="bone bone-bar"/><span class="bone bone-value"/><span class="bone bone-meta"/></div></div>
                <div class="loading-foot"><span class="bone bone-foot"/></div>
              </div>
            </div>
            <div v-else-if="connectionError && !state.accounts.length" class="empty empty-state">
              <span class="empty-glyph empty-glyph-warning"><AppIcon name="alert" :size="18"/></span>
              <h2>Accounts unavailable</h2>
              <p>{{ connectionError }}</p>
              <div class="empty-actions"><button class="button button-primary button-large" :disabled="busy" @click="refresh"><AppIcon name="refresh" :size="14"/>Try again</button></div>
            </div>
            <div v-else-if="!state.accounts.length" class="empty empty-state">
              <span class="empty-glyph"><AppIcon name="margin" :size="18"/></span>
              <h2>Add your accounts</h2>
              <p>Connect Claude or Codex accounts already signed in on this device.</p>
              <div class="empty-actions">
                <button class="button button-primary button-large" :disabled="busy" @click="discover"><AppIcon name="search" :size="14"/>Find accounts</button>
                <button class="text-button" @click="openSettings('accounts')"><AppIcon name="folder" :size="13"/>Add a config folder</button>
              </div>
              <p class="empty-note">Reads CLI sign-ins. Changes them only when you ask.</p>
            </div>
            <div v-else ref="accountList" class="account-list">
              <template v-if="compact && visibleAccounts.length">
                <div class="section compact-table">
                  <div class="compact-columns" aria-hidden="true"><span>Session</span><span>Weekly</span><span>Resets</span></div>
                  <ul class="group compact-list" @keydown="moveRowFocus">
                    <li v-for="account in visibleAccounts" :key="account.id" class="compact-item" :class="{ expanded: expandedId === account.id }">
                      <AccountRow :account="account" :settings="state.settings" :now="now" :pinned="isPinned(account)" :expanded="expandedId === account.id" :connection-error="connectionError" :controls="`account-${account.id}`" @toggle="toggleExpanded(account.id)"/>
                      <div v-if="expandedId === account.id" :id="`account-${account.id}`" class="compact-detail"><AccountCard :account="account" :demo="demo" :settings="state.settings" :now="now" :pinned="isPinned(account)" :active="isActive(account)" :busy="busy" :connection-error="connectionError" @pin="togglePin(account)" @refresh="refresh"/></div>
                    </li>
                  </ul>
                </div>
              </template>
              <template v-else-if="!compact"><AccountCard v-for="account in visibleAccounts" :key="account.id" :account="account" :demo="demo" :settings="state.settings" :now="now" :pinned="isPinned(account)" :active="isActive(account)" :busy="busy" :connection-error="connectionError" @pin="togglePin(account)" @refresh="refresh"/></template>
              <div v-if="!visibleAccounts.length" class="filter-empty"><AppIcon :name="filter === 'claude' ? 'claude' : 'codex'" :size="25"/><p>No {{ filter === 'claude' ? 'Claude' : 'Codex' }} accounts yet.</p><button class="text-button" @click="openSettings('accounts')">Add an account<AppIcon name="plus" :size="13"/></button></div>
            </div>
          </main>
          <StartAtLoginPrompt v-if="showStartPrompt" :warning="installWarning" :busy="busy" @accept="answerStartPrompt(true)" @dismiss="answerStartPrompt(false)"/>
          <footer class="popover-footer app-footer">
            <span class="status sync-status" :class="{ 'is-warning': statusTone === 'warning' }" role="status">
              <span class="dot" :class="statusDot" aria-hidden="true"/>
              <button v-if="showsAttention" class="text-button attention-button" @click="showAttention">{{ status }}</button>
              <template v-else>{{ status }}</template>
            </span>
            <span class="spacer"/>
            <button class="text-button" @click="openSettings('accounts')"><AppIcon name="plus" :size="13"/>Add account</button>
          </footer>
        </template>

        <SettingsPanel v-else :update-state="updater.state.value" :update-busy="updater.busy.value" :demo="demo" @check-update="updater.check" @install-update="updater.install" :accounts="state.accounts" :recovered="state.recovered" :hidden-count="state.ignoredSources.length" :can-choose-folder="desktop || demo" :choose-folder="pickFolder" :settings="state.settings" :busy="busy" :initial-tab="settingsTab" :save="saveSettings" :add="addAccount" :remove="removeAccount" :rename="renameAccount" :active-ids="state.switching.activeAccountIds" :restore-offer="liveRestoreOffer(state.switching.restore, now)" :preview-make-active="previewMakeActive" :make-active="makeActive" :restore-backup="restoreSwitchBackup" :dismiss-restore="dismissSwitchRestore" :notification-failed-at="state.notificationFailedAt" :send-test-notification="sendTestNotification" :install-warning="installWarning" :preview-report="previewProblemReport" :open-report="openProblemReport" @back="page = 'overview'" @discover="discover" @show-hidden="restoreIgnored"/>
        <div v-if="demo" class="preview-ribbon">Interface preview<span aria-hidden="true">·</span><span>Sample data</span></div>
        <div ref="toastRegion" class="toast-region" @pointerenter="toastHovered = true; syncToastHold()" @pointerleave="toastHovered = false; syncToastHold()" @focusin="toastFocused = true; syncToastHold()" @focusout="onToastFocusOut">
          <div v-for="live in toastRoles" :key="live" :role="live">
            <Transition name="toast">
              <div v-if="message && (message.kind === 'error') === (live === 'alert')" class="toast toast-message" :class="{ 'toast-error': message.kind === 'error' }">
                <AppIcon :name="message.kind === 'error' ? 'alert' : 'check'" :size="14"/>
                <span>{{ message.text }}</span>
                <button v-if="message.action" class="toast-action" :disabled="busy" @click="message.action.run()">{{ message.action.label }}</button>
                <button class="icon-button icon-button-small toast-dismiss" aria-label="Dismiss message" @click="message = null"><AppIcon name="close" :size="12"/></button>
              </div>
            </Transition>
          </div>
        </div>
      </div>
    </div>
  </div>
  </TooltipProvider>
</template>
