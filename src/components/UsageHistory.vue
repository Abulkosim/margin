<script setup lang="ts">
import { computed, onUnmounted, ref, useId, watch } from 'vue'
import { TabsContent, TabsList, TabsRoot, TabsTrigger } from 'reka-ui'
import type { Account } from '../lib/model'
import { quotaTone, relativeAge } from '../lib/format'
import type { HistoryState } from '../lib/accountHistory'
import { historyReadings, historySegments, historyTicks, historyWindows, observedHourChange } from '../lib/history'
import AppIcon from './AppIcon.vue'

const props = defineProps<{ account: Account; state: HistoryState; now: number }>()
defineEmits<{ retry: [] }>()
const selectedWindow = ref('')
const selectedIndex = ref(0)
const points = computed(() => props.state.kind === 'ready' ? props.state.history.points : [])
const windows = computed(() => historyWindows(props.account.snapshot?.windows ?? [], points.value))
const readings = computed(() => historyReadings(points.value, selectedWindow.value))
const segments = computed(() => historySegments(readings.value))
const selected = computed(() => readings.value[selectedIndex.value])
const first = computed(() => readings.value.at(0))
const last = computed(() => readings.value.at(-1))
const change = computed(() => observedHourChange(readings.value, props.now))
const timestamp = (time: number): string => new Date(time).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })
const percentage = (value: number): string => String(Math.round(value * 10) / 10)
const boundaryLabel = { gap: 'Readings resumed', reset: 'First reading in new period', reading: 'New reading' }
const boundaryBadge = { gap: 'Readings resumed', reset: 'New period', reading: 'New reading' }
const selectedDescription = computed(() => selected.value ? `${percentage(selected.value.remaining)}% remaining, ${timestamp(selected.value.timestamp)}${selected.value.boundary ? `, ${boundaryLabel[selected.value.boundary]}` : ''}` : '')

// The chart is drawn in CSS pixels, one pixel per percentage point, so hairlines stay hairlines at any width.
const plotTop = 6.5
const plotHeight = 100
const chartHeight = plotTop * 2 + plotHeight
const inset = 5
const chartWidth = ref(320)
const canvas = ref<HTMLElement | null>(null)
const gradient = useId()
const span = computed(() => Math.max(1, (last.value?.timestamp ?? 0) - (first.value?.timestamp ?? 0)))
const x = (time: number): number => inset + (time - (first.value?.timestamp ?? time)) / span.value * (chartWidth.value - inset * 2)
const y = (remaining: number): number => plotTop + 100 - remaining
const crisp = (value: number): number => Math.floor(value) + 0.5
const rule = (time: number): string => `M${crisp(x(time))} ${plotTop}V${plotTop + plotHeight}`
const path = (segment: typeof readings.value): string => segment.map((point, index) => `${index ? 'L' : 'M'}${x(point.timestamp).toFixed(2)},${y(point.remaining).toFixed(2)}`).join(' ')
const tone = (remaining: number) => quotaTone(100 - remaining)
const lowStop = (y(20) - 0.75) / chartHeight
const emptyStop = (y(0) - 0.5) / chartHeight

const grid = computed(() => [100, 50, 0].map(value => `M${inset} ${y(value)}H${chartWidth.value - inset}`).join(' '))
const segmentPaths = computed(() => segments.value.map(segment => ({ path: path(segment), isolated: segment.length === 1 ? segment[0] : undefined })))
const markers = computed(() => readings.value.filter(point => point.boundary === 'reset' || point.boundary === 'reading').map(point => ({ at: point.at, path: rule(point.timestamp) })))
const gaps = computed(() => readings.value.flatMap((point, index) => {
  const previous = readings.value[index - 1]
  if (point.boundary !== 'gap' || !previous) return []
  return [{ at: point.at, x: x(previous.timestamp), width: Math.max(0, x(point.timestamp) - x(previous.timestamp)) }]
}))
const ticks = computed(() => first.value && last.value ? historyTicks(first.value.timestamp, last.value.timestamp, Math.max(1, Math.floor(chartWidth.value / 84))) : [])
const tickLabel = (time: number): string => {
  const date = new Date(time)
  return date.getHours() || date.getMinutes() ? date.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' }) : date.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
}
const axis = computed(() => ticks.value.map(time => ({ time, left: x(time), label: tickLabel(time) })).filter(tick => tick.left >= 24 && tick.left <= chartWidth.value - 24))
const legend = computed(() => ({
  low: readings.value.some(point => point.remaining > 0 && tone(point.remaining)['quota-low']),
  empty: readings.value.some(point => tone(point.remaining)['quota-empty']),
  marker: markers.value.length > 0,
  gap: gaps.value.length > 0,
}))

let observer: ResizeObserver | undefined
function measure(): void {
  const width = canvas.value?.clientWidth
  if (width) chartWidth.value = width
}
watch(canvas, element => {
  observer?.disconnect()
  if (!element) return
  measure()
  if (typeof ResizeObserver !== 'function') return
  observer ??= new ResizeObserver(measure)
  observer.observe(element)
}, { flush: 'post' })
onUnmounted(() => observer?.disconnect())

watch(windows, value => {
  if (!value.some(window => window.id === selectedWindow.value)) selectedWindow.value = value[0]?.id ?? ''
}, { immediate: true })
watch(readings, value => { selectedIndex.value = Math.max(0, value.length - 1) }, { immediate: true })

function inspect(event: KeyboardEvent): void {
  const deltas: Record<string, number> = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1, PageDown: -10, PageUp: 10 }
  if (event.key === 'Home') selectedIndex.value = 0
  else if (event.key === 'End') selectedIndex.value = readings.value.length - 1
  else if (deltas[event.key] !== undefined) selectedIndex.value += deltas[event.key] ?? 0
  else return
  selectedIndex.value = Math.max(0, Math.min(readings.value.length - 1, selectedIndex.value))
  event.preventDefault()
}
function pointAt(event: PointerEvent): void {
  if (!(event.currentTarget instanceof SVGSVGElement) || !first.value || !last.value) return
  const bounds = event.currentTarget.getBoundingClientRect()
  const position = ((event.clientX - bounds.left) / bounds.width * chartWidth.value - inset) / (chartWidth.value - inset * 2)
  const time = first.value.timestamp + position * (last.value.timestamp - first.value.timestamp)
  let distance = Infinity
  readings.value.forEach((point, index) => {
    if (Math.abs(point.timestamp - time) < distance) { distance = Math.abs(point.timestamp - time); selectedIndex.value = index }
  })
}
</script>

<template>
  <section class="usage-history" aria-label="Usage history">
    <p v-if="state.kind === 'loading'" class="history-state" role="status"><span class="dot dot-pulse" aria-hidden="true"/>Loading history…</p>
    <div v-else-if="state.kind === 'error'" class="history-state history-problem" role="status"><AppIcon name="alert" :size="13"/><p>{{ state.message }}</p><button class="button button-small" @click="$emit('retry')">Try again</button></div>
    <template v-else>
      <p v-if="state.history.error" class="history-state history-problem" role="status"><AppIcon name="alert" :size="13"/><span>{{ state.history.error }}</span></p>
      <TabsRoot v-model="selectedWindow" class="history-tabs">
        <TabsList class="tabs history-windows" aria-label="History window"><TabsTrigger v-for="window in windows" :key="window.id" :value="window.id">{{ window.label }}</TabsTrigger></TabsList>
        <TabsContent :value="selectedWindow" class="history-panel">
          <div v-if="readings.length < 2" class="history-empty" role="status">
            <span class="row-icon" aria-hidden="true"><AppIcon name="history" :size="14"/></span>
            <div class="row-copy"><p class="row-title">{{ readings.length ? 'First reading recorded.' : 'No history yet.' }}</p><p class="row-hint">Keep Margin running to record usage over time.</p></div>
          </div>
          <template v-else>
            <div class="history-reading">
              <strong :class="selected ? tone(selected.remaining) : undefined">{{ selected ? percentage(selected.remaining) : '–' }}<span>% remaining</span></strong>
              <span class="history-when"><span v-if="selected?.boundary" class="badge">{{ boundaryBadge[selected.boundary] }}</span>{{ selected ? timestamp(selected.timestamp) : '' }}</span>
            </div>
            <div class="history-plot">
              <div class="history-scale" aria-hidden="true"><span>100%</span><span>50%</span><span>0%</span></div>
              <div ref="canvas" class="history-canvas">
                <svg class="history-chart" :viewBox="`0 0 ${chartWidth} ${chartHeight}`" preserveAspectRatio="none" role="slider" tabindex="0" aria-label="Recorded usage; use arrow keys to inspect readings" :aria-valuemin="1" :aria-valuemax="readings.length" :aria-valuenow="selectedIndex + 1" :aria-valuetext="selectedDescription" @keydown="inspect" @pointermove="pointAt" @pointerdown="pointAt">
                  <defs>
                    <linearGradient :id="gradient" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" :y2="chartHeight">
                      <stop offset="0" class="history-stop"/><stop :offset="lowStop" class="history-stop"/>
                      <stop :offset="lowStop" class="history-stop-low"/><stop :offset="emptyStop" class="history-stop-low"/>
                      <stop :offset="emptyStop" class="history-stop-empty"/><stop offset="1" class="history-stop-empty"/>
                    </linearGradient>
                  </defs>
                  <g aria-hidden="true">
                    <rect v-for="gap in gaps" :key="gap.at" :x="gap.x" :y="plotTop" :width="gap.width" :height="plotHeight" class="history-gap"/>
                    <path v-for="time in ticks" :key="time" :d="rule(time)" class="history-tick"/>
                    <path :d="grid" class="history-grid"/>
                    <path v-for="point in markers" :key="point.at" :d="point.path" class="history-marker"/>
                    <path v-if="selected" :d="rule(selected.timestamp)" class="history-cursor"/>
                    <template v-for="(segment, index) in segmentPaths" :key="index">
                      <path :d="segment.path" class="history-line" :stroke="`url(#${gradient})`"/>
                      <circle v-if="segment.isolated" :cx="x(segment.isolated.timestamp)" :cy="y(segment.isolated.remaining)" r="1.5" class="history-point" :class="tone(segment.isolated.remaining)"/>
                    </template>
                    <circle v-if="selected" :cx="x(selected.timestamp)" :cy="y(selected.remaining)" r="3.5" class="history-dot" :class="tone(selected.remaining)"/>
                  </g>
                </svg>
              </div>
              <div v-if="axis.length > 1" class="history-axis" aria-hidden="true"><span v-for="tick in axis" :key="tick.time" :style="{ left: `${tick.left}px` }">{{ tick.label }}</span></div>
              <div v-else class="history-axis history-axis-ends" aria-hidden="true"><span>{{ first ? timestamp(first.timestamp) : '' }}</span><span>{{ last ? timestamp(last.timestamp) : '' }}</span></div>
            </div>
            <ul class="history-legend">
              <li><span class="history-key history-key-line" aria-hidden="true"/>Remaining</li>
              <li v-if="legend.low"><span class="history-key history-key-line history-key-low" aria-hidden="true"/>20% or less</li>
              <li v-if="legend.empty"><span class="history-key history-key-line history-key-empty" aria-hidden="true"/>Limit reached</li>
              <li v-if="legend.marker"><span class="history-key history-key-marker" aria-hidden="true"/>New period</li>
              <li v-if="legend.gap"><span class="history-key history-key-gap" aria-hidden="true"/>No readings</li>
            </ul>
            <div class="history-notes">
              <p v-if="change !== null" class="history-change">{{ percentage(change) }} percentage points used in the last hour</p>
              <p class="history-meta">{{ last ? `Latest reading ${relativeAge(last.at, now)} · ` : '' }}This device, last 7 days</p>
            </div>
          </template>
        </TabsContent>
      </TabsRoot>
    </template>
  </section>
</template>
