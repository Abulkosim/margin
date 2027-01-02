import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import test from 'node:test'

test('the shared design system matches its recorded checksum', () => {
  const actual = execFileSync(process.execPath, ['scripts/design-checksum.mjs'], { encoding: 'utf8' }).trim()
  const recorded = readFileSync('src/design/CHECKSUM', 'utf8').trim()
  assert.equal(actual, recorded, 'The shared design files changed. Apply the same change in the sibling apps, then run `node scripts/design-checksum.mjs --write` in each so they all record the same checksum.')
})
