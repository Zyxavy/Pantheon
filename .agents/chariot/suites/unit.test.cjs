'use strict'

const test = require('node:test')
const assert = require('node:assert/strict')
const os = require('node:os')
const path = require('node:path')
const { spawnSync } = require('node:child_process')

function cleanEnv(extra = {}) {
  const env = { ...process.env, ...extra }
  delete env.NODE_TEST_CONTEXT
  return env
}

function runCheck(cmd, args, extraEnv = {}, timeout = 180000) {
  const result = spawnSync(cmd, args, {
    timeout,
    windowsHide: true,
    encoding: 'utf8',
    env: cleanEnv(extraEnv),
  })
  if (result.error) throw result.error
  assert.equal(
    result.status,
    0,
    `${cmd} ${args.join(' ')} failed (exit ${result.status}):\n${(result.stdout || '').trim()}\n${(result.stderr || '').trim()}`
  )
}

test('Node unit tests for Chariot and tool filter plugins', () => {
  runCheck(process.execPath, [
    '--test',
    'devices/atlas/tests/atlas-tools.test.mjs',
    'devices/helios/tests/chariot.test.cjs',
    'devices/helios/tests/helios-tools.test.mjs',
    'projects/pan/tests/pan-tools.test.mjs',
  ])
})

test('PowerShell bootstrap and recovery checks for Helios and Hermes', () => {
  runCheck('powershell.exe', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', 'tests/helios.ps1'])
  runCheck('powershell.exe', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', 'tests/hermes.ps1'])
})

test('Relative links across documentation and agent map', () => {
  const py = process.platform === 'win32' ? 'python' : 'python3'
  runCheck(py, ['-I', 'for-agents/_tools/links.py', '.', '--skip', 'logs'])
})

test('Rust unit tests for chariot-search, chariot-cli, and pan-status', () => {
  const searchTarget = path.join(os.tmpdir(), 'pantheon-chariot-search-target')
  runCheck('cargo', ['test', '--locked', '--manifest-path', 'projects/chariot-search/Cargo.toml'], {
    CARGO_TARGET_DIR: searchTarget,
  })
  const cliTarget = path.join(os.tmpdir(), 'pantheon-chariot-cli-target')
  runCheck('cargo', ['test', '--manifest-path', 'projects/chariot-cli/Cargo.toml'], {
    CARGO_TARGET_DIR: cliTarget,
  })
  const statusTarget = path.join(os.tmpdir(), 'pantheon-pan-status-target')
  runCheck('cargo', ['test', '--manifest-path', 'projects/pan-status/Cargo.toml'], {
    CARGO_TARGET_DIR: statusTarget,
  })
})
