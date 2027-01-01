import assert from 'node:assert/strict'
import test from 'node:test'
import { historyTicks } from '../../src/lib/history.ts'

const local = (day: number, hour: number, minute = 0): number => new Date(2026, 9, day, hour, minute).getTime()

test('axis marks sit on local clock boundaries inside the recorded span', () => {
  const ticks = historyTicks(local(17, 10, 41), local(17, 13, 41), 4)
  assert.deepEqual(ticks, [local(17, 11), local(17, 12), local(17, 13)])
})

test('a tighter limit picks a coarser step instead of crowding the axis', () => {
  const [start, end] = [local(17, 10, 41), local(17, 13, 41)]
  assert.deepEqual(historyTicks(start, end, 2), [local(17, 12)])
  for (const limit of [1, 2, 3, 4, 6, 12]) {
    const ticks = historyTicks(start, end, limit)
    assert.ok(ticks.length <= limit, `limit ${limit}`)
    assert.ok(ticks.every(tick => tick >= start && tick <= end), `range at limit ${limit}`)
  }
})

test('a week of readings is marked at local midnights', () => {
  const ticks = historyTicks(local(10, 9), local(17, 9), 4)
  assert.deepEqual(ticks, [local(12, 0), local(14, 0), local(16, 0)])
  assert.ok(ticks.every(tick => new Date(tick).getHours() === 0))
})

test('no marks for an empty, reversed or unreadable span', () => {
  assert.deepEqual(historyTicks(local(17, 10), local(17, 10), 4), [])
  assert.deepEqual(historyTicks(local(17, 11), local(17, 10), 4), [])
  assert.deepEqual(historyTicks(Number.NaN, local(17, 10), 4), [])
  assert.deepEqual(historyTicks(local(17, 10), local(17, 12), 0), [])
})
