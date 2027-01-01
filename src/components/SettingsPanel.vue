<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogOverlay, AlertDialogPortal, AlertDialogRoot, AlertDialogTitle, TabsContent, TabsList, TabsRoot, TabsTrigger } from 'reka-ui'
import { accountIdSchema, providerSchema, type Account, type AccountId, type MakeActivePreview, type Provider, type RestoreOffer, type Settings } from '../lib/model'
import { accountSource, providerName } from '../lib/format'
import { isMac } from '../lib/platform'
import AppIcon from './AppIcon.vue'
import InstallWarning from './InstallWarning.vue'
import MakeActiveDialog from './settings/MakeActiveDialog.vue'
import NotificationSettings from './settings/NotificationSettings.vue'
import ReportProblem from './settings/ReportProblem.vue'
import UpdateSettings from './settings/UpdateSettings.vue'
import type { ProblemReport } from '../lib/report'
import type { UpdateState } from '../lib/updater'
import AppSelect from './ui/AppSelect.vue'
import AppSwitch from './ui/AppSwitch.vue'
import AppTooltip from './ui/AppTooltip.vue'

const props = defineProps<{
  updateState: UpdateState; updateBusy: boolean; demo: boolean;
  accounts: Account[]; recovered: string[]; hiddenCount: number; canChooseFolder: boolean; settings: Settings; busy: boolean; initialTab: 'general' | 'accounts';
  save: (settings: Settings) => Promise<boolean>;
  add: (provider: Provider, path: string) => Promise<boolean>;
  remove: (id: AccountId) => Promise<boolean>;
  rename: (id: AccountId, label: string) => Promise<boolean>;
  chooseFolder: (provider: Provider) => Promise<string | null>;
  activeIds: string[]; restoreOffer: RestoreOffer | null;
  previewMakeActive: (id: AccountId) => Promise<MakeActivePreview | null>;
  makeActive: (preview: MakeActivePreview) => Promise<boolean>;
  restoreBackup: (id: string) => Promise<boolean>;
  dismissRestore: (id: string) => Promise<boolean>;
  notificationFailedAt: string | null;
  sendTestNotification: () => Promise<boolean>;
  installWarning: boolean;
  previewReport: (version: string) => Promise<ProblemReport | null>;
  openReport: () => Promise<boolean>;
}>()
defineEmits<{ back: []; discover: []; showHidden: []; checkUpdate: []; installUpdate: [] }>()
const tab = ref(props.initialTab)
const adding = ref(false)
const provider = ref<Provider>('claude')
const path = ref('')
const pathInput = ref<HTMLInputElement | null>(null)
const removeTarget = ref<Account | null>(null)
const removeFailed = ref(false)
const removeButton = ref<HTMLButtonElement | null>(null)
const renameTarget = ref<AccountId | null>(null)
const renameLabel = ref('')
const renameInput = ref<HTMLInputElement | null>(null)
const renameButtons = new Map<AccountId, HTMLElement>()
const addAccountButton = ref<HTMLButtonElement | null>(null)
let removeTrigger: HTMLElement | null = null
const switchPreview = ref<MakeActivePreview | null>(null)
let switchTrigger: HTMLElement | null = null
const restoreReason = computed(() => {
  const offer = props.restoreOffer
  if (!offer) return ''
  if (offer.reason === 'verifyFailed') return `${offer.provider === 'claude' ? 'Claude Code' : 'Codex'} changed the sign-in during the switch.`
  if (offer.reason === 'rollbackFailed') return 'A switch failed and couldn’t be undone.'
  return 'A switch didn’t finish.'
})
const formError = ref<string | null>(null)
const choosing = ref(false)
const hiddenNote = computed(() => props.hiddenCount === 1 ? '1 removed account hidden from Find accounts' : `${props.hiddenCount} removed accounts hidden from Find accounts`)
const everyAccount = computed(() => isMac && props.settings.trayStyle === 'number')
const selectedMode = computed(() => {
  if (props.settings.trayMode === 'all') return everyAccount.value ? 'all' : 'lowest'
  return props.settings.trayMode === 'pinned' ? props.settings.pinnedAccountId ?? 'lowest' : 'lowest'
})
const trayOptions = computed(() => [
  { value: 'lowest', label: 'Lowest remaining' },
  ...(everyAccount.value ? [{ value: 'all', label: 'Every account' }] : []),
  ...props.accounts.map(account => ({ value: account.id, label: account.label, description: providerName(account.provider) })),
])
const styleOptions: { value: Settings['trayStyle']; label: string }[] = [
  { value: 'number', label: 'Number' },
  { value: 'ring', label: 'Ring' },
]
const metricOptions: { value: Settings['trayMetric']; label: string }[] = [
  { value: 'core', label: 'Session + weekly' },
  { value: 'session', label: 'Session' },
  { value: 'weekly', label: 'Weekly' },
  { value: 'all', label: 'Any limit' },
]
const layoutOptions: { value: Settings['overviewLayout']; label: string }[] = [
  { value: 'cards', label: 'Cards' },
  { value: 'compact', label: 'Compact' },
]
const orderOptions: { value: Settings['accountOrder']; label: string }[] = [
  { value: 'urgency', label: 'Lowest remaining' },
  { value: 'added', label: 'As added' },
]
const layoutShortcuts = isMac ? '⌘1 / ⌘2' : 'Ctrl+1 / Ctrl+2'
const pathPlaceholder = computed(() => provider.value === 'claude' ? '~/.claude-work' : '~/.codex-work')
/** On macOS Claude Code keeps the sign-in in the Keychain, so no .credentials.json exists to point at. */
const pathHint = computed<{ lead: string; command: string | null }>(() => {
  const folder = path.value.trim() || pathPlaceholder.value
  if (provider.value === 'codex') return { lead: 'The folder containing auth.json. Sign in first: ', command: `CODEX_HOME=${folder} codex login` }
  if (isMac) return { lead: 'Sign in there first: ', command: `CLAUDE_CONFIG_DIR=${folder} claude` }
  return { lead: 'The folder containing .credentials.json. Sign in with the CLI first.', command: null }
})
const refreshOptions = computed(() => intervalOptions([30, 60, 120, 300], props.settings.pollIntervalSeconds))
const idleOptions = computed(() => intervalOptions([300, 600, 900], props.settings.idlePollIntervalSeconds))
const themes: { id: Settings['theme']; label: string; icon: 'system' | 'sun' | 'moon' }[] = [
  { id: 'system', label: 'System', icon: 'system' },
  { id: 'light', label: 'Light', icon: 'sun' },
  { id: 'dark', label: 'Dark', icon: 'moon' },
]

watch(() => props.initialTab, value => { tab.value = value })

function intervalOptions(presets: number[], current: number): { value: string; label: string }[] {
  return [...new Set([...presets, current])].sort((a, b) => a - b).map(seconds => ({
    value: String(seconds),
    label: seconds % 60 === 0 ? `${seconds / 60} ${seconds === 60 ? 'minute' : 'minutes'}` : `${seconds} seconds`,
  }))
}

function setTab(value: unknown): void {
  if (value === 'general' || value === 'accounts') tab.value = value
}

function setRenameInput(element: unknown): void {
  renameInput.value = element instanceof HTMLInputElement ? element : null
}

function setRenameButton(id: AccountId, element: unknown): void {
  if (element instanceof HTMLElement) renameButtons.set(id, element)
  else renameButtons.delete(id)
}

function accountHint(account: Account): string {
  const who = account.identity.email ?? providerName(account.provider)
  return account.identity.plan ? `${who} · ${account.identity.plan}` : who
}

function openRemove(account: Account, event: MouseEvent): void {
  removeFailed.value = false
  removeTrigger = event.currentTarget instanceof HTMLElement ? event.currentTarget : null
  removeTarget.value = account
}

function closeRemove(open: boolean): void {
  if (!open && !props.busy) removeTarget.value = null
}

function escapeRemove(event: KeyboardEvent): void {
  event.preventDefault()
  event.stopPropagation()
  closeRemove(false)
}

function restoreRemoveFocus(event: Event): void {
  event.preventDefault()
  if (removeTrigger?.isConnected) removeTrigger.focus()
  else (addAccountButton.value ?? pathInput.value)?.focus()
  removeTrigger = null
}

const canMakeActive = (account: Account): boolean => account.source.kind === 'configDir' && !props.activeIds.includes(account.id)

async function openMakeActive(account: Account, event: MouseEvent): Promise<void> {
  switchTrigger = event.currentTarget instanceof HTMLElement ? event.currentTarget : null
  switchPreview.value = await props.previewMakeActive(account.id)
}

async function confirmMakeActive(): Promise<void> {
  const preview = switchPreview.value
  if (!preview) return
  await props.makeActive(preview)
  switchPreview.value = null
}

function restoreSwitchFocus(event: Event): void {
  event.preventDefault()
  if (switchTrigger?.isConnected) switchTrigger.focus()
  else addAccountButton.value?.focus()
  switchTrigger = null
}

async function patchSettings(patch: Partial<Settings>): Promise<void> {
  await props.save({ ...props.settings, ...patch })
}

async function setIntervalSetting(selection: string, key: 'pollIntervalSeconds' | 'idlePollIntervalSeconds'): Promise<void> {
  const value = Number(selection)
  if (Number.isFinite(value)) await patchSettings({ [key]: value })
}

async function setTray(value: string): Promise<void> {
  if (value === 'lowest') await patchSettings({ trayMode: 'lowest', pinnedAccountId: null })
  else if (value === 'all' && everyAccount.value) await patchSettings({ trayMode: 'all', pinnedAccountId: null })
  else {
    const id = accountIdSchema.safeParse(value)
    if (id.success && props.accounts.some(account => account.id === id.data)) await patchSettings({ trayMode: 'pinned', pinnedAccountId: id.data })
  }
}

async function setMetric(value: string): Promise<void> {
  const metric = metricOptions.find(option => option.value === value)
  if (metric) await patchSettings({ trayMetric: metric.value })
}

async function setStyle(value: string): Promise<void> {
  const style = styleOptions.find(option => option.value === value)
  if (style) await patchSettings({ trayStyle: style.value })
}

async function setLayout(value: string): Promise<void> {
  const layout = layoutOptions.find(option => option.value === value)
  if (layout) await patchSettings({ overviewLayout: layout.value })
}

async function setOrder(value: string): Promise<void> {
  const order = orderOptions.find(option => option.value === value)
  if (order) await patchSettings({ accountOrder: order.value })
}

async function openAdd(): Promise<void> {
  adding.value = true
  formError.value = null
  await nextTick()
  pathInput.value?.focus()
}

async function pickFolder(): Promise<void> {
  if (choosing.value) return
  choosing.value = true
  try {
    const selected = await props.chooseFolder(provider.value)
    if (selected) {
      path.value = selected
      formError.value = null
    }
  } finally {
    choosing.value = false
    pathInput.value?.focus()
  }
}

async function closeAdd(): Promise<void> {
  adding.value = false
  await nextTick()
  addAccountButton.value?.focus()
}

async function submitAccount(): Promise<void> {
  const cleanPath = path.value.trim()
  if (!cleanPath) { formError.value = 'Enter the account’s config folder.'; return }
  const parsedProvider = providerSchema.parse(provider.value)
  if (await props.add(parsedProvider, cleanPath)) {
    path.value = ''
    formError.value = null
    adding.value = false
  }
}

async function startRename(account: Account): Promise<void> {
  renameTarget.value = account.id
  renameLabel.value = account.label
  await nextTick()
  renameInput.value?.focus()
  renameInput.value?.select()
}

async function closeRename(): Promise<void> {
  const id = renameTarget.value
  renameTarget.value = null
  await nextTick()
  if (id) renameButtons.get(id)?.focus()
}

async function submitRename(): Promise<void> {
  if (!renameTarget.value || !renameLabel.value.trim()) return
  if (await props.rename(renameTarget.value, renameLabel.value.trim())) await closeRename()
}

async function confirmRemove(): Promise<void> {
  if (!removeTarget.value) return
  removeFailed.value = false
  if (await props.remove(removeTarget.value.id)) removeTarget.value = null
  else {
    removeFailed.value = true
    await nextTick()
    removeButton.value?.focus()
  }
}
</script>

<template>
  <AlertDialogRoot :open="removeTarget !== null" @update:open="closeRemove">
    <TabsRoot :model-value="tab" class="settings-view" @update:model-value="setTab">
      <header class="settings-header">
        <AppTooltip text="Back" :keys="['Esc']"><button class="icon-button back-button" aria-label="Back to overview" @click="$emit('back')"><AppIcon name="back" :size="16"/></button></AppTooltip>
        <h1 class="popover-title">Settings</h1>
        <span class="settings-autosave">Saves automatically</span>
      </header>
      <TabsList class="segmented settings-tabs" aria-label="Settings sections">
        <TabsTrigger value="general">General</TabsTrigger>
        <TabsTrigger value="accounts">Accounts <span class="count">{{ accounts.length }}</span></TabsTrigger>
      </TabsList>

      <TabsContent value="general" class="settings-content scroll">
        <p v-if="recovered.length" class="banner" role="status"><AppIcon name="alert" :size="14"/><span>{{ recovered.join(' ') }} A backup is kept next to the settings file.</span></p>
        <section class="section settings-section">
          <div class="section-head"><h2 class="section-label">Appearance</h2></div>
          <div class="group">
            <div class="row settings-row theme-row">
              <div class="row-copy"><div id="theme-label" class="row-title">Theme</div></div>
              <div class="segmented theme-options" role="group" aria-labelledby="theme-label"><button v-for="theme in themes" :key="theme.id" type="button" :aria-pressed="settings.theme === theme.id" :disabled="busy" @click="patchSettings({ theme: theme.id })"><AppIcon :name="theme.icon" :size="13"/>{{ theme.label }}</button></div>
            </div>
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="overview-layout">Overview</label><p class="row-hint">Compact shows one row per account. {{ layoutShortcuts }} to switch.</p></div>
              <AppSelect id="overview-layout" :model-value="settings.overviewLayout" :options="layoutOptions" :disabled="busy" @update:model-value="setLayout"/>
            </div>
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="account-order">Account order</label><p class="row-hint">{{ settings.accountOrder === 'urgency' ? 'Pinned account stays first.' : 'Same order as Accounts.' }}</p></div>
              <AppSelect id="account-order" :model-value="settings.accountOrder" :options="orderOptions" :disabled="busy" @update:model-value="setOrder"/>
            </div>
          </div>
        </section>
        <section class="section settings-section">
          <div class="section-head"><h2 class="section-label">Tray</h2></div>
          <div class="group">
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="tray-account">Tray account</label><p class="row-hint">{{ selectedMode === 'all' ? 'One number per account, in Accounts order.' : 'Which account the icon follows.' }}</p></div>
              <AppSelect id="tray-account" :model-value="selectedMode" :options="trayOptions" :disabled="busy" @update:model-value="setTray"/>
            </div>
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="tray-metric">Tray shows</label><p class="row-hint">Which limits the icon counts.</p></div>
              <AppSelect id="tray-metric" :model-value="settings.trayMetric" :options="metricOptions" :disabled="busy" @update:model-value="setMetric"/>
            </div>
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="tray-style">Tray style</label><p class="row-hint">{{ settings.trayStyle === 'number' ? 'Percent left over a meter.' : 'A ring that drains.' }}</p></div>
              <AppSelect id="tray-style" :model-value="settings.trayStyle" :options="styleOptions" :disabled="busy" @update:model-value="setStyle"/>
            </div>
            <div v-if="isMac && settings.trayStyle === 'ring'" class="row settings-row">
              <div class="row-copy"><div id="tray-percent-label" class="row-title">Show percentage next to icon</div></div>
              <AppSwitch :model-value="settings.trayShowPercent" aria-labelledby="tray-percent-label" :disabled="busy" @update:model-value="patchSettings({ trayShowPercent: $event })"/>
            </div>
          </div>
        </section>
        <section class="section settings-section">
          <div class="section-head"><h2 class="section-label">Refresh</h2></div>
          <div class="group">
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="refresh-interval">Refresh while open</label></div>
              <AppSelect id="refresh-interval" :model-value="String(settings.pollIntervalSeconds)" :options="refreshOptions" :disabled="busy" @update:model-value="setIntervalSetting($event, 'pollIntervalSeconds')"/>
            </div>
            <div class="row settings-row">
              <div class="row-copy"><label class="row-title" for="idle-interval">Refresh in background</label></div>
              <AppSelect id="idle-interval" :model-value="String(settings.idlePollIntervalSeconds)" :options="idleOptions" :disabled="busy" @update:model-value="setIntervalSetting($event, 'idlePollIntervalSeconds')"/>
            </div>
          </div>
        </section>
        <NotificationSettings :settings="settings" :busy="busy" :failed-at="notificationFailedAt" :send-test="sendTestNotification" @change="patchSettings"/>
        <section class="section settings-section">
          <div class="section-head"><h2 class="section-label">Startup</h2></div>
          <div class="group">
            <div class="row settings-row">
              <div class="row-copy"><div id="autostart-label" class="row-title">Start at login</div></div>
              <AppSwitch :model-value="settings.autostart" aria-labelledby="autostart-label" :disabled="busy" @update:model-value="patchSettings({ autostart: $event, autostartPromptDismissed: true })"/>
            </div>
            <div v-if="installWarning" class="settings-note"><InstallWarning/></div>
          </div>
        </section>
        <UpdateSettings :state="updateState" :busy="updateBusy" :demo="demo" :auto-check="settings.autoCheckUpdates" :settings-busy="busy" @check="$emit('checkUpdate')" @install="$emit('installUpdate')" @auto-check="patchSettings({ autoCheckUpdates: $event })"/>
        <ReportProblem :busy="busy" :preview="previewReport" :open="openReport"/>
      </TabsContent>

      <TabsContent value="accounts" class="settings-content scroll">
        <div v-if="restoreOffer" class="banner switch-restore" role="alert">
          <AppIcon name="alert" :size="14"/>
          <div class="banner-copy">
            <p><strong>{{ restoreReason }}</strong> Restore the sign-ins saved before it. Backups older than a few hours may need sign-in again.</p>
            <div class="banner-actions"><button class="button button-small" :disabled="busy" @click="restoreBackup(restoreOffer.id)">Restore backup</button><button class="text-button" :disabled="busy" @click="dismissRestore(restoreOffer.id)">Dismiss</button></div>
          </div>
        </div>
        <section class="section">
          <div class="section-head"><h2 class="section-label">Your accounts</h2><button v-if="accounts.length" class="text-button" :disabled="busy" @click="$emit('discover')"><AppIcon name="refresh" :size="13"/>Find accounts</button></div>
          <div class="group">
            <div v-if="!accounts.length" class="empty settings-empty">
              <span class="empty-glyph"><AppIcon name="folder" :size="18"/></span>
              <h2>No accounts connected</h2>
              <p>Find a Claude or Codex account signed in on this device, or add its config folder.</p>
              <button class="button" :disabled="busy" @click="$emit('discover')"><AppIcon name="refresh" :size="13"/>Find accounts</button>
            </div>
            <article v-for="account in accounts" :key="account.id" class="managed-account">
              <div class="row managed-account-heading">
                <span class="row-icon"><AppIcon :name="account.provider" :size="14"/></span>
                <form v-if="renameTarget === account.id" class="rename-form" @submit.prevent="submitRename">
                  <label class="sr-only" :for="`rename-${account.id}`">Account name</label>
                  <input :id="`rename-${account.id}`" :ref="setRenameInput" v-model="renameLabel" class="text-input" maxlength="48" autocomplete="off" :disabled="busy" @keydown.esc.stop="closeRename">
                  <button class="button" type="submit" :disabled="busy || !renameLabel.trim()">Save</button>
                  <AppTooltip text="Cancel" :keys="['Esc']"><button class="icon-button" type="button" aria-label="Cancel rename" @click="closeRename"><AppIcon name="close" :size="14"/></button></AppTooltip>
                </form>
                <template v-else>
                  <div class="row-copy managed-account-copy">
                    <div class="managed-account-title"><h3>{{ account.label }}</h3><span v-if="activeIds.includes(account.id)" class="badge badge-accent active-tag"><span class="dot dot-accent"/>Active</span></div>
                    <p class="row-hint">{{ accountHint(account) }}</p>
                  </div>
                  <div class="managed-account-actions">
                    <AppTooltip text="Rename account"><button :ref="element => setRenameButton(account.id, element)" class="icon-button" :aria-label="`Rename ${account.label}`" :disabled="busy" @click="startRename(account)"><AppIcon name="edit" :size="14"/></button></AppTooltip>
                    <AppTooltip text="Remove account"><button class="icon-button remove-button" :aria-label="`Remove ${account.label}`" :disabled="busy" @click="openRemove(account, $event)"><AppIcon name="trash" :size="14"/></button></AppTooltip>
                  </div>
                </template>
              </div>
              <div class="managed-account-footer">
                <AppTooltip :text="accountSource(account)"><div class="account-path" tabindex="0"><span class="mono">{{ accountSource(account) }}</span></div></AppTooltip>
                <button v-if="canMakeActive(account)" class="text-button make-active-button" :aria-label="`Make ${account.label} active`" :disabled="busy" @click="openMakeActive(account, $event)"><AppIcon name="swap" :size="13"/>Make active<span class="badge">Beta</span></button>
              </div>
            </article>
            <button v-if="!adding" ref="addAccountButton" class="row add-account-button" :disabled="busy" @click="openAdd"><span class="row-icon"><AppIcon name="plus" :size="14"/></span>Add account</button>
            <form v-else class="add-account-form" @submit.prevent="submitAccount" @keydown.esc.stop="closeAdd">
              <h3 class="row-title">Add account</h3>
              <div class="segmented provider-options" role="group" aria-label="Provider"><button v-for="choice in providerSchema.options" :key="choice" type="button" :aria-pressed="provider === choice" @click="provider = choice"><AppIcon :name="choice" :size="13"/>{{ providerName(choice) }}</button></div>
              <div class="field">
                <label class="field-label" for="account-path">Config folder</label>
                <div class="path-field"><input id="account-path" ref="pathInput" v-model="path" class="text-input mono" :placeholder="pathPlaceholder" autocomplete="off" spellcheck="false" :disabled="busy" :aria-invalid="Boolean(formError)" :aria-describedby="formError ? 'path-help path-error' : 'path-help'"><button v-if="canChooseFolder" class="button" type="button" :disabled="busy || choosing" @click="pickFolder"><AppIcon name="folder" :size="13"/>Choose folder…</button></div>
                <p id="path-help" class="row-hint field-hint">{{ pathHint.lead }}<code v-if="pathHint.command">{{ pathHint.command }}</code></p>
                <p v-if="formError" id="path-error" class="field-error" role="alert">{{ formError }}</p>
              </div>
              <div class="form-actions"><button class="button" type="button" aria-label="Cancel adding account" @click="closeAdd">Cancel</button><button class="button button-primary" type="submit" :disabled="busy">Connect account</button></div>
            </form>
          </div>
          <p v-if="hiddenCount" class="settings-caption hidden-note"><span>{{ hiddenNote }}</span><button class="text-button" type="button" :disabled="busy" @click="$emit('showHidden')">Show them</button></p>
        </section>
        <p class="settings-caption"><AppIcon name="lock" :size="13"/><span>Margin reads your CLI sign-ins. It changes them only when you choose Make active.</span></p>
      </TabsContent>
    </TabsRoot>

    <AlertDialogPortal to=".popover">
      <AlertDialogOverlay class="modal-backdrop">
        <AlertDialogContent class="confirm-dialog" @escape-key-down="escapeRemove" @close-auto-focus="restoreRemoveFocus">
          <AlertDialogTitle as="h2">Remove {{ removeTarget?.label }}?</AlertDialogTitle>
          <AlertDialogDescription as="p">Removes the account and its usage history from Margin. CLI credentials are not deleted.</AlertDialogDescription>
          <p v-if="removeFailed" class="field-error" role="alert">Couldn’t remove this account. Try again.</p>
          <div class="dialog-actions"><AlertDialogCancel class="button" tabindex="0" :disabled="busy">Keep account</AlertDialogCancel><button ref="removeButton" class="button button-danger" tabindex="0" :disabled="busy" @click="confirmRemove">Remove account</button></div>
        </AlertDialogContent>
      </AlertDialogOverlay>
    </AlertDialogPortal>
  </AlertDialogRoot>
  <MakeActiveDialog :preview="switchPreview" :busy="busy" @confirm="confirmMakeActive" @close="switchPreview = null" @closed="restoreSwitchFocus"/>
</template>
