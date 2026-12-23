'use strict'

const { spawnSync } = require('node:child_process')
const test = require('node:test')
const assert = require('node:assert/strict')

function query(...args) {
  const result = spawnSync('adb.exe', args, { encoding: 'utf8', windowsHide: true, timeout: 12000 })
  if (result.status !== 0) throw Error('ADB unavailable or query failed')
  return result.stdout.trim()
}

const devices = query('devices').split(/\r?\n/).filter(line => /\sdevice$/.test(line))
const skip = devices.length === 1 ? false : 'Connect exactly one authorized device'
const shell = (...args) => query('-s', devices[0].split(/\s/)[0], 'shell', ...args)

test('Android finished booting', { skip }, () => {
  assert.ok(shell('getprop', 'sys.boot_completed') === '1')
})
for (const service of ['package', 'activity', 'window']) {
  test(service + ' service available', { skip }, () => {
    assert.ok(shell('service', 'check', service).endsWith(': found'))
  })
}
