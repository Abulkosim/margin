import { chromium } from '@playwright/test'
import { spawn } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const outFlag = args.indexOf('--out')
const out = outFlag === -1 ? root : resolve(args[outFlag + 1])
const given = args.find((arg, index) => /^https?:/.test(arg) && index !== outFlag + 1)

const NOW = new Date('2027-01-04T14:20:00Z')
const TIME_ZONE = 'UTC'
const WIDTH = 420
const HEIGHT = 660
const THEMES = ['light', 'dark']

const font = readFileSync(createRequire(import.meta.url).resolve('@fontsource-variable/inter/files/inter-latin-opsz-normal.woff2')).toString('base64')
const tokens = readFileSync(join(root, 'src/design/tokens.css'), 'utf8')

/** The native window has no CSS shadow, the system draws it: the `.desktop-stage` rules from `src/styles/shell.css`. */
const windowChrome = '.popover{box-shadow:none}.popover::after{content:"";position:absolute;z-index:90;inset:0;border-radius:inherit;box-shadow:inset 0 0 0 1px var(--line);pointer-events:none}'

async function startServer() {
  const port = Number(process.env.MARGIN_SHOTS_PORT ?? 1437)
  const origin = `http://127.0.0.1:${port}`
  const server = spawn(process.execPath, [join(root, 'node_modules/vite/bin/vite.js'), '--host', '127.0.0.1', '--port', String(port), '--strictPort'], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] })
  const exited = new Promise((_, reject) => server.once('exit', code => reject(new Error(`The preview server exited with code ${code}; its message is above.`))))
  const ready = (async () => {
    for (let attempt = 0; attempt < 120; attempt += 1) {
      if (await fetch(origin).then(response => response.ok, () => false)) return
      await new Promise(done => setTimeout(done, 250))
    }
    throw new Error(`The preview server did not answer at ${origin}.`)
  })()
  await Promise.race([ready, exited]).catch(error => { server.kill(); throw error })
  return { origin, stop: () => server.kill() }
}

function write(path, buffer) {
  const target = join(out, path)
  mkdirSync(dirname(target), { recursive: true })
  writeFileSync(target, buffer)
  console.log(path)
}

async function openSettings(page) {
  await page.getByRole('button', { name: 'Open settings' }).click()
  await page.getByRole('heading', { name: 'Settings' }).waitFor()
}

const popoverShots = [
  { name: 'overview', query: 'demo=1' },
  { name: 'compact', query: 'demo=1&state=compact&layout=compact', centred: true },
  {
    name: 'history', query: 'demo=1',
    async prepare(page) {
      const account = page.getByRole('article', { name: 'Personal, Claude' })
      await account.getByRole('button', { name: 'History', exact: true }).click()
      await account.getByRole('region', { name: 'Usage history' }).waitFor()
      await account.evaluate(element => element.scrollIntoView({ block: 'start' }))
    },
  },
  { name: 'settings', query: 'demo=1', themes: ['light'], prepare: openSettings },
  {
    name: 'settings-menu', query: 'demo=1',
    async prepare(page) {
      await openSettings(page)
      await page.getByRole('combobox', { name: 'Tray account', exact: true }).click()
      await page.getByRole('listbox').waitFor()
    },
  },
]

async function capturePopover(browser, origin, shot, theme) {
  const context = await browser.newContext({
    viewport: { width: WIDTH, height: HEIGHT },
    deviceScaleFactor: 2,
    reducedMotion: 'reduce',
    colorScheme: theme,
    locale: 'en-US',
    timezoneId: TIME_ZONE,
    userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36',
  })
  const page = await context.newPage()
  await page.clock.setFixedTime(NOW)
  await page.goto(`${origin}/?${shot.query}&theme=${theme}`)
  await page.locator('.app-shell.is-preview').waitFor()
  await page.evaluate(() => document.fonts.ready)
  await page.addStyleTag({ content: shot.centred ? `${windowChrome}.preview-stage{align-items:center!important}` : windowChrome })
  await shot.prepare?.(page)
  await page.mouse.move(0, 0)
  await page.waitForTimeout(400)
  const buffer = await page.screenshot({ omitBackground: true })
  await context.close()
  return buffer
}

const dataUrl = buffer => `data:image/png;base64,${buffer.toString('base64')}`
const brandMark = size => `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="2.6"><path d="M19.15 6.3a9 9 0 1 0 1.45 8.3"/><path d="M8.5 12h7"/></svg>`

const compositeBase = `
@font-face{font-family:"Inter Variable";font-weight:100 900;font-display:block;src:url(data:font/woff2;base64,${font}) format("woff2")}
${tokens}
*{box-sizing:border-box;margin:0}
body{overflow:hidden;color:var(--ink);font:var(--weight-regular) var(--text-md)/1.45 var(--font-sans);font-synthesis:none;-webkit-font-smoothing:antialiased;font-variant-numeric:tabular-nums;letter-spacing:var(--tracking-normal)}
.window{position:relative;width:${WIDTH}px;height:${HEIGHT}px}
.window::before{content:"";position:absolute;inset:8px 6px 6px;border-radius:var(--radius-xl);box-shadow:var(--shadow)}
.window img{position:relative;display:block;width:${WIDTH}px;height:${HEIGHT}px}`

const windowImage = popover => `<div class="window"><img src="${dataUrl(popover)}" alt=""></div>`

/** The template tray ring from `src-tauri/src/core/ring.rs`: track, arc from 12 o'clock, centre dot at 20% or less. */
function trayRing(size, remaining) {
  const stroke = 0.17 * size
  const radius = 0.47 * size - stroke / 2
  const centre = size / 2
  const circumference = 2 * Math.PI * radius
  const dot = remaining <= 0.2 ? `<circle cx="${centre}" cy="${centre}" r="${0.15 * size}" fill="currentColor" stroke="none"/>` : ''
  return `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" fill="none" stroke="currentColor">
    <circle cx="${centre}" cy="${centre}" r="${radius}" stroke-width="${stroke * 0.55}" opacity=".5"/>
    <circle cx="${centre}" cy="${centre}" r="${radius}" stroke-width="${stroke}" stroke-linecap="round" stroke-dasharray="${circumference * remaining} ${circumference}" transform="rotate(-90 ${centre} ${centre})"/>
    ${dot}
  </svg>`
}

function heroPage(theme, popover) {
  const date = new Intl.DateTimeFormat('en-US', { weekday: 'short', month: 'short', day: 'numeric', timeZone: TIME_ZONE }).format(NOW).replace(',', '')
  const time = new Intl.DateTimeFormat('en-US', { hour: 'numeric', minute: '2-digit', timeZone: TIME_ZONE }).format(NOW)
  return `<!doctype html><html data-theme="${theme}"><meta charset="utf-8"><style>${compositeBase}
html,body{width:1200px;height:760px}
body{position:relative;background:var(--stage)}
.bar{position:absolute;z-index:1;inset:0 0 auto;display:flex;align-items:center;gap:20px;height:30px;padding:0 14px;background:var(--surface-translucent);box-shadow:0 1px 0 var(--line);font-weight:var(--weight-medium)}
.bar strong{font-weight:var(--weight-semibold)}
.bar .spacer{flex:1}
.bar .status{display:flex;align-items:center;gap:14px}
.bar .tray{position:relative;display:grid;place-items:center;width:30px;height:22px;border-radius:5px;background:var(--pressed)}
.bar .glyph{color:var(--secondary)}
.tray .window{position:absolute;top:25px;left:50%;margin-left:${-WIDTH / 2}px}
.side{position:absolute;top:206px;left:56px;width:600px}
.side h1{font-size:var(--text-lg);font-weight:var(--weight-semibold);letter-spacing:var(--tracking-tight)}
.side p{margin-top:2px;color:var(--secondary)}
.terminal{margin-top:12px;overflow:hidden;border-radius:var(--radius-lg);background:var(--card);color:var(--ink);box-shadow:var(--shadow)}
.terminal header{display:flex;align-items:center;height:34px;padding:0 14px;background:var(--raised);color:var(--secondary);font-size:var(--text-sm)}
.terminal header i{width:11px;height:11px;margin-right:8px;border-radius:50%;background:var(--pressed)}
.terminal header span{flex:1;margin-right:57px;text-align:center}
.terminal pre{padding:18px 20px 22px;font:13px/1.95 var(--font-mono);letter-spacing:0}
.terminal b{color:var(--accent);font-weight:400}
.terminal u{display:inline-block;width:8px;height:16px;background:var(--ink);vertical-align:-3px}
.note{position:absolute;left:56px;bottom:28px;padding:5px 12px;border-radius:999px;background:var(--surface);box-shadow:0 0 0 1px var(--line);color:var(--tertiary);font-size:var(--text-sm);font-weight:var(--weight-medium)}
</style>
<div class="bar"><strong>Terminal</strong><span>Shell</span><span>Edit</span><span>View</span><span>Window</span><span class="spacer"></span>
  <div class="status"><span class="tray">${trayRing(18, 0.18)}${windowImage(popover)}</span>
  <svg class="glyph" width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="2" y="5" width="14" height="8" rx="2.5"/></svg>
  <svg class="glyph" width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="9" cy="9" r="6"/></svg>
  <span>${date}&ensp;${time}</span></div></div>
<div class="side"><h1>Same numbers in your terminal</h1><p>margin --line also works as a Claude Code statusline</p>
  <div class="terminal" data-theme="dark"><header><i></i><i></i><i></i><span>~/work/app</span></header><pre><b>$</b> margin --line
Claude 72%·2h18m   42%·4d6h   │ Codex 91%·3h40m   68%·5d2h
<b>$</b> <u></u></pre></div></div>
<div class="note">Preview with sample data</div></html>`
}

function cardPage(popover, line) {
  return `<!doctype html><html data-theme="light"><meta charset="utf-8"><style>${compositeBase}
html,body{width:1280px;height:640px}
body{display:grid;grid-template-columns:1fr 480px;align-items:center;background:var(--surface)}
.copy{padding:0 40px 0 96px}
.brand{display:flex;align-items:center;gap:14px;font-size:30px;font-weight:var(--weight-semibold);letter-spacing:var(--tracking-tight)}
h1{margin-top:44px;font-size:62px;line-height:1.08;font-weight:var(--weight-semibold);letter-spacing:-.03em}
p{margin-top:28px;color:var(--secondary);font-size:24px}
.stage{align-self:stretch;margin:56px 0 0;padding:20px 0 0 30px;overflow:hidden;border-radius:24px 0 0 0;background:var(--stage);box-shadow:0 0 0 1px var(--line)}
</style>
<div class="copy"><div class="brand">${brandMark(36)}Margin</div><h1>Claude Code and Codex usage in your menu bar</h1><p>${line}</p></div>
<div class="stage">${windowImage(popover)}</div></html>`
}

async function render(browser, html, width, height, deviceScaleFactor) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor })
  await page.setContent(html)
  await page.evaluate(() => document.fonts.ready)
  const buffer = await page.screenshot()
  await page.close()
  return buffer
}

const server = given ? { origin: given.replace(/\/$/, ''), stop() {} } : await startServer()
const browser = await chromium.launch()
try {
  const overview = {}
  for (const shot of popoverShots) {
    for (const theme of shot.themes ?? THEMES) {
      const buffer = await capturePopover(browser, server.origin, shot, theme)
      if (shot.name === 'overview') overview[theme] = buffer
      write(`docs/images/${shot.name}-${theme}.png`, buffer)
    }
  }
  for (const theme of THEMES) write(`docs/images/hero-${theme}.png`, await render(browser, heroPage(theme, overview[theme]), 1200, 760, 2))
  write('docs/images/social-preview.png', await render(browser, cardPage(overview.light, 'macOS · Windows · Free · MIT'), 1280, 640, 1))
  write('site/og.png', await render(browser, cardPage(overview.light, 'Multiple accounts · macOS and Windows · Open source'), 1280, 640, 1))
} finally {
  await browser.close()
  server.stop()
}
