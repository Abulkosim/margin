<script setup lang="ts">
defineProps<{ name: 'margin' | 'refresh' | 'settings' | 'plus' | 'back' | 'chevron' | 'check' | 'copy' | 'close' | 'pin' | 'claude' | 'codex' | 'folder' | 'edit' | 'trash' | 'alert' | 'sun' | 'moon' | 'system' | 'swap' | 'external' | 'wick' | 'display' | 'battery' | 'bolt' | 'clock' | 'terminal' | 'app' | 'lid' | 'power' | 'network' | 'cpu' | 'spark' | 'more' | 'updown' | 'chevron-right' | 'info' | 'minus' | 'pause' | 'play' | 'history' | 'bell' | 'keyboard' | 'download' | 'link' | 'lock' | 'eye' | 'search' | 'dot' | 'weir' | 'upload' | 'wifi' | 'offline' | 'router' | 'globe' | 'dns' | 'pulse' | 'report' | 'export'; size?: number }>()
</script>

<template>
  <svg :width="size ?? 16" :height="size ?? 16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <template v-if="name === 'margin'"><path d="M19.15 6.3a9 9 0 1 0 1.45 8.3" stroke-width="2.6"/><path d="M8.5 12h7" stroke-width="2.6"/></template>
    <template v-else-if="name === 'refresh'"><path d="M20 10a8.1 8.1 0 0 0-14-4L3 9m0-6v6h6M4 14a8.1 8.1 0 0 0 14 4l3-3m0 6v-6h-6"/></template>
    <template v-else-if="name === 'settings'"><path d="m9 3-.7 2.2-2 .9-2.1-.5L2.7 8.2l1.5 1.7v2.3l-1.5 1.7 1.5 2.6 2.1-.5 2 .9L9 19h3l.7-2.1 2-.9 2.1.5 1.5-2.6-1.5-1.7V9.9l1.5-1.7-1.5-2.6-2.1.5-2-.9L12 3z" transform="translate(1.5 1)"/><circle cx="12" cy="12" r="3"/></template>
    <path v-else-if="name === 'plus'" d="M12 5v14M5 12h14"/>
    <path v-else-if="name === 'back'" d="m14 6-6 6 6 6"/>
    <path v-else-if="name === 'chevron'" d="m8 10 4 4 4-4"/>
    <path v-else-if="name === 'check'" d="m5 12 4 4L19 6"/>
    <template v-else-if="name === 'copy'"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></template>
    <path v-else-if="name === 'close'" d="m6 6 12 12M6 18 18 6"/>
    <path v-else-if="name === 'pin'" d="m16 3 5 5-4 1-4 5-1 4-6-6 4-1 5-4zM8 16l-5 5"/>
    <g v-else-if="name === 'claude'" stroke-width="1.8"><path d="m12 3 .2 18M3 12l18-.3M5.8 5.7l12.4 12.5M5.6 18.1 18.4 5.7M8.6 3.8l6.8 16.4M3.8 15.4l16.4-6.8M3.7 8.6l16.6 6.8M8.6 20.3l6.8-16.6"/></g>
    <template v-else-if="name === 'codex'"><path d="m8 7-5 5 5 5m8-10 5 5-5 5m-3-12-2 14" stroke-width="1.9"/></template>
    <path v-else-if="name === 'folder'" d="M3 7V5a1 1 0 0 1 1-1h5l2 3h9a1 1 0 0 1 1 1v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/>
    <template v-else-if="name === 'edit'"><path d="m15 4 5 5M4 20l5-1L21 7a2 2 0 0 0-5-4L4 15z"/></template>
    <template v-else-if="name === 'trash'"><path d="M3 6h18M8 6V3h8v3M5 6l1 14h12l1-14M10 10v6m4-6v6"/></template>
    <template v-else-if="name === 'alert'"><circle cx="12" cy="12" r="9"/><path d="M12 7v6m0 4h.01"/></template>
    <template v-else-if="name === 'sun'"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"/></template>
    <path v-else-if="name === 'moon'" d="M20 14a8 8 0 0 1-10-10A9 9 0 1 0 20 14Z"/>
    <template v-else-if="name === 'system'"><rect x="3" y="4" width="18" height="13" rx="2"/><path d="M8 21h8m-4-4v4"/></template>
    <path v-else-if="name === 'swap'" d="m16 3 4 4-4 4M20 7H8M8 21l-4-4 4-4M4 17h12"/>
    <template v-else-if="name === 'external'"><path d="M14 3h7v7M21 3l-11 11M10 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-5"/></template>
    <template v-else-if="name === 'wick'"><rect x="8.25" y="11.25" width="7.5" height="10" rx="1.6" fill="currentColor" stroke="none"/><path d="M12 2.6c1.6 2.3 2.9 3.8 2.9 5.6a2.9 2.9 0 0 1-5.8 0c0-1.8 1.3-3.3 2.9-5.6z" fill="currentColor" stroke="none"/></template>
    <template v-else-if="name === 'display'"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M9 20h6"/></template>
    <template v-else-if="name === 'battery'"><rect x="2.5" y="7" width="17" height="10" rx="2.5"/><path d="M22 11v2"/></template>
    <path v-else-if="name === 'bolt'" d="M13 2 4 14h7l-1 8 9-12h-7z"/>
    <template v-else-if="name === 'clock'"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></template>
    <template v-else-if="name === 'terminal'"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="m7.5 9.5 3 2.5-3 2.5M13 15h3.5"/></template>
    <template v-else-if="name === 'app'"><rect x="4" y="4" width="16" height="16" rx="4.5"/></template>
    <template v-else-if="name === 'lid'"><path d="M4 17h16l-1.5-11h-13z"/><path d="M2 20h20"/></template>
    <template v-else-if="name === 'power'"><path d="M12 3v8"/><path d="M6.4 6.6a8 8 0 1 0 11.2 0"/></template>
    <path v-else-if="name === 'network'" d="M8 20V5M4 9l4-4 4 4M16 4v15m-4-4 4 4 4-4"/>
    <template v-else-if="name === 'cpu'"><rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9.5" y="9.5" width="5" height="5" rx=".8"/><path d="M9.5 2.5V6m5-3.5V6m-5 12v3.5m5-3.5v3.5M2.5 9.5H6m-3.5 5H6m12-5h3.5m-3.5 5h3.5"/></template>
    <path v-else-if="name === 'spark'" d="M12 4c.6 4.3 3.4 7.4 8 8-4.6.6-7.4 3.7-8 8-.6-4.3-3.4-7.4-8-8 4.6-.6 7.4-3.7 8-8z"/>
    <g v-else-if="name === 'more'" fill="currentColor" stroke="none"><circle cx="5" cy="12" r="1.4"/><circle cx="12" cy="12" r="1.4"/><circle cx="19" cy="12" r="1.4"/></g>
    <path v-else-if="name === 'updown'" d="m8 9 4-4 4 4M8 15l4 4 4-4"/>
    <path v-else-if="name === 'chevron-right'" d="m10 8 4 4-4 4"/>
    <template v-else-if="name === 'info'"><circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-9.5h.01"/></template>
    <path v-else-if="name === 'minus'" d="M5 12h14"/>
    <path v-else-if="name === 'pause'" d="M9 6v12m6-12v12"/>
    <path v-else-if="name === 'play'" d="m8 5 11 7-11 7z"/>
    <template v-else-if="name === 'history'"><path d="M3 12a9 9 0 1 0 3-6.7L3 8m0-5v5h5"/><path d="M12 8v4l3 2"/></template>
    <path v-else-if="name === 'bell'" d="M6 9a6 6 0 0 1 12 0c0 6 2 7 2 8H4c0-1 2-2 2-8zm4 11a2 2 0 0 0 4 0"/>
    <template v-else-if="name === 'keyboard'"><rect x="2.5" y="6" width="19" height="12" rx="2.5"/><path d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M7 14h10"/></template>
    <path v-else-if="name === 'download'" d="M12 4v11m0 0-4-4m4 4 4-4M5 20h14"/>
    <path v-else-if="name === 'link'" d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>
    <template v-else-if="name === 'lock'"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></template>
    <template v-else-if="name === 'eye'"><path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.5"/></template>
    <template v-else-if="name === 'search'"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/></template>
    <circle v-else-if="name === 'dot'" cx="12" cy="12" r="3" fill="currentColor" stroke="none"/>
    <template v-else-if="name === 'weir'"><path d="M6.3 17.7a8 8 0 1 1 11.4 0" stroke-width="2.4"/><circle cx="12" cy="12.6" r="1.6" fill="currentColor" stroke="none"/></template>
    <path v-else-if="name === 'upload'" d="M12 20V9m0 0-4 4m4-4 4 4M5 4h14"/>
    <template v-else-if="name === 'wifi'"><path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M8.6 15.9a5 5 0 0 1 6.8 0"/><circle cx="12" cy="19.2" r="1.2" fill="currentColor" stroke="none"/></template>
    <template v-else-if="name === 'offline'"><path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M8.6 15.9a5 5 0 0 1 6.8 0M4 4l16 16"/><circle cx="12" cy="19.2" r="1.2" fill="currentColor" stroke="none"/></template>
    <template v-else-if="name === 'router'"><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 16.5h.01M11 16.5h.01M8.5 9.5a5 5 0 0 1 7 0M6 7a8.5 8.5 0 0 1 12 0"/></template>
    <template v-else-if="name === 'globe'"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></template>
    <template v-else-if="name === 'dns'"><path d="M4 6h10M4 12h16M4 18h7"/><circle cx="18" cy="6" r="2"/><circle cx="15" cy="18" r="2"/></template>
    <path v-else-if="name === 'pulse'" d="M3 12h4l2.5-6 4 12 2.5-6h5"/>
    <template v-else-if="name === 'report'"><path d="M7 3h7l4 4v13a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z"/><path d="M14 3v4h4M9 13h6M9 17h4"/></template>
    <path v-else-if="name === 'export'" d="M12 15V3.5M7.5 8 12 3.5 16.5 8M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-7"/>
  </svg>
</template>
