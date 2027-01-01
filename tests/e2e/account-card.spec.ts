import { expect, test, type Locator, type Page } from '@playwright/test'
import { createDemoState } from '../../src/lib/demo.ts'
import type { AppState } from '../../src/lib/model.ts'

const card = (page: Page, name: string): Locator => page.getByRole('article', { name })

async function bridge(page: Page, state: AppState): Promise<void> {
  await page.addInitScript(state => {
    window.__TAURI__ = {
      core: {
        async invoke(command) {
          if (command === 'get_state') return state
          if (command === 'get_popover_placement') return { revision: 0, arrowX: null }
          if (command === 'get_update_status') return { kind: 'idle' }
          if (command === 'get_account_history') return { points: [] }
          return null
        },
      },
      event: { async listen() { return () => {} } },
    }
  }, state)
}

const edges = (locator: Locator): Promise<{ left: number; right: number }[]> => locator.evaluateAll(nodes => nodes.map(node => {
  const box = node.getBoundingClientRect()
  return { left: Math.round(box.left), right: Math.round(box.right) }
}))
const distinct = (values: number[]): number => new Set(values).size

for (const width of [420, 360]) {
  test(`limit rows share one column grid across accounts at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 660 })
    await page.goto('/?demo=1')
    await expect(page.locator('.quota-window')).toHaveCount(6)
    const [labels, tracks, values, chips] = await Promise.all(['.quota-label', '.quota-track', '.quota-value', '.model-chips'].map(selector => edges(page.locator(`.account-card ${selector}`))))
    expect(distinct(labels!.map(box => box.left))).toBe(1)
    expect(distinct(tracks!.map(box => box.left))).toBe(1)
    expect(distinct(tracks!.map(box => box.right))).toBe(1)
    expect(distinct(values!.map(box => box.right))).toBe(1)
    expect(distinct([...chips!.map(box => box.left), tracks![0]!.left])).toBe(1)
  })
}

test('a low limit is amber and an exhausted one is red', async ({ page }) => {
  const state = createDemoState('single')
  const snapshot = state.accounts[0]?.snapshot
  if (!snapshot) throw new Error('Missing fixture')
  snapshot.windows = snapshot.windows.map(window => window.id === 'five_hour' ? { ...window, usedPercent: 100 } : window.id === 'seven_day' ? { ...window, usedPercent: 85 } : window.label === 'Fable' ? { ...window, usedPercent: 100 } : window)
  await bridge(page, state)
  await page.goto('/')
  const personal = card(page, 'Personal, Claude')
  const tone = (name: string): Promise<string> => page.evaluate(name => {
    const probe = document.body.appendChild(document.createElement('span'))
    probe.style.color = `var(${name})`
    const color = getComputedStyle(probe).color
    probe.remove()
    return color
  }, name)
  const session = personal.getByRole('progressbar', { name: 'Session remaining', exact: true })
  await expect(session).toHaveAttribute('aria-valuenow', '0')
  await expect(session).toHaveClass(/meter-danger/)
  await expect(personal.locator('.quota-value').first()).toHaveText('0%')
  await expect(personal.locator('.quota-value').first()).toHaveCSS('color', await tone('--danger'))
  expect(await session.evaluate(node => getComputedStyle(node).backgroundColor)).not.toBe(await personal.getByRole('progressbar', { name: 'Weekly remaining', exact: true }).evaluate(node => getComputedStyle(node).backgroundColor))
  const weekly = personal.getByRole('progressbar', { name: 'Weekly remaining', exact: true })
  await expect(weekly).toHaveClass(/meter-warning/)
  await expect(weekly).not.toHaveClass(/meter-danger/)
  await expect(personal.locator('.quota-value').nth(1)).toHaveCSS('color', await tone('--warning'))
  await expect(personal.locator('.model-chip').filter({ hasText: 'Fable' }).locator('.model-chip-value')).toHaveCSS('color', await tone('--danger'))
  await expect(personal.getByRole('progressbar', { name: 'Sonnet weekly remaining', exact: true })).not.toHaveClass(/quota-low/)
})

test('details and history open below the foot and the toggles stay in place', async ({ page }) => {
  await page.goto('/?demo=1&order=added')
  const work = card(page, 'Work, Codex')
  const foot = work.locator('.account-foot')
  const details = work.getByRole('button', { name: '1 more window' })
  const history = work.getByRole('button', { name: 'History', exact: true })
  const before = await Promise.all([history.boundingBox(), details.boundingBox()])
  await details.click()
  const less = work.getByRole('button', { name: 'Show less' })
  const panel = page.locator(`#${await less.getAttribute('aria-controls')}`)
  await expect(panel.locator('.quota-window')).toHaveCount(1)
  await expect(panel.locator('.balance-line')).toHaveCount(2)
  const [footBox, panelBox, historyBox, lessBox] = await Promise.all([foot.boundingBox(), panel.boundingBox(), history.boundingBox(), less.boundingBox()])
  expect(panelBox!.y).toBeGreaterThanOrEqual(footBox!.y + footBox!.height - 0.5)
  expect(historyBox).toEqual(before[0])
  expect(lessBox!.x).toBe(before[1]!.x)
  expect(lessBox!.y).toBe(before[1]!.y)
  const extra = await edges(panel.locator('.quota-track'))
  const core = await edges(work.locator('.quota-list .quota-track'))
  expect(extra[0]).toEqual(core[0])
  await history.click()
  const region = work.getByRole('region', { name: 'Usage history' })
  await expect(region).toBeVisible()
  expect((await region.boundingBox())!.y).toBeGreaterThanOrEqual((await panel.boundingBox())!.y + (await panel.boundingBox())!.height - 0.5)
  await less.click()
  await expect(panel).toHaveCount(0)
  await expect(region).toBeVisible()
})

test('state badges sit beside the name and the pin stays visible', async ({ page }) => {
  await page.goto('/?demo=1&state=idle&order=added')
  await expect(card(page, 'Personal, Claude').locator('.account-title')).toHaveText('PersonalMax 5×ActiveIdle')
  await expect(card(page, 'Work, Codex').locator('.account-title')).toHaveText('WorkProLast known')
  await expect(card(page, 'Studio, Claude').locator('.account-title')).toHaveText('StudioPro')
  for (const account of await page.getByRole('article').all()) await expect(account.getByRole('button', { name: /^Pin .+ to tray$/ })).toBeVisible()
  const pin = card(page, 'Work, Codex').getByRole('button', { name: 'Pin Work to tray' })
  await pin.click()
  await expect(card(page, 'Work, Codex').getByRole('button', { name: 'Unpin Work from tray' })).toHaveAttribute('aria-pressed', 'true')
})

test('a long name keeps its badges on the line and wraps them in a narrow window', async ({ page }) => {
  const state = createDemoState(null)
  state.accounts = state.accounts.map((account, index) => index === 0 ? { ...account, label: 'Client work for Northwind Engineering Studio 24' } : account)
  await bridge(page, state)
  await page.goto('/')
  const long = card(page, 'Client work for Northwind Engineering Studio 24, Claude')
  const tops = (): Promise<number[]> => long.locator('.account-title > *').evaluateAll(nodes => nodes.map(node => Math.round(node.getBoundingClientRect().top + node.getBoundingClientRect().height / 2)))
  await expect(long.locator('.account-plan')).toBeVisible()
  expect(distinct(await tops())).toBe(1)
  expect(await long.locator('h2').evaluate(node => node.scrollWidth > node.clientWidth)).toBe(true)
  await page.setViewportSize({ width: 280, height: 620 })
  await expect.poll(async () => distinct(await tops())).toBeGreaterThan(1)
  await expect(long.locator('.active-tag')).toBeVisible()
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true)
})

test('an expanded compact row shows the card without repeating the name and plan', async ({ page }) => {
  await page.goto('/?demo=1&layout=compact')
  await page.locator('.compact-row').first().click()
  const detail = page.locator('.compact-detail .account-card')
  await expect(detail).toHaveCount(1)
  await expect(detail.locator('h2')).toBeHidden()
  await expect(detail.locator('.account-plan')).toBeHidden()
  await expect(detail.locator('.account-mark')).toBeHidden()
  await expect(detail.locator('.account-email')).toBeVisible()
  await expect(detail.getByRole('button', { name: /tray$/ })).toBeVisible()
  await expect(detail).toHaveCSS('box-shadow', 'none')
  await expect(detail.locator('.quota-window')).toHaveCount(2)
})
