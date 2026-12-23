'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')

test('UTC offset crosses the month boundary', () => {
  assert.equal(Date.parse('2026-02-28T23:30:00-01:00'), Date.parse('2026-03-01T00:30:00Z'))
})

test('zero overrides replace the entire charge', () => {
  const price = (override, total) => override ?? total
  assert.equal(price(0, 150), 0)
  assert.equal(price(null, 150), 150)
})
