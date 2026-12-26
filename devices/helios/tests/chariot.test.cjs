'use strict'

const assert = require('node:assert/strict')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const test = require('node:test')
const { spawnSync } = require('node:child_process')

const runPath = path.resolve(__dirname, '..', 'chariot', 'run.cjs')
const { filterLogcat, parsePageRange, validateFindTerm } = require(runPath)

test('validateFindTerm accepts plain fragments and rejects traversal or operators', () => {
  assert.equal(validateFindTerm('  helios-tools.mjs  '), 'helios-tools.mjs')
  for (const bad of ['', '   ', '-flag', '../secret', 'a/b', 'a\\b', '*.txt', 'a|b', 'a;b']) {
    assert.throws(() => validateFindTerm(bad), /Invalid search term/)
  }
})

test('parsePageRange defaults to 1-10, parses single/range, and caps at 20 pages', () => {
  assert.deepEqual(parsePageRange(null), { start: 1, end: 10 })
  assert.deepEqual(parsePageRange('3'), { start: 3, end: 3 })
  assert.deepEqual(parsePageRange('2-7'), { start: 2, end: 7 })
  for (const bad of ['0', '5-2', '1-25', 'abc', '1-']) {
    assert.throws(() => parsePageRange(bad))
  }
})

test('filterLogcat strips non-error noise and deduplicates repeated timestamps', () => {
  const sample = [
    '12-23 14:10:01.100 100 100 D ActivityThread: noise',
    '12-23 14:10:01.200 100 100 E AndroidRuntime: FATAL EXCEPTION: main',
    '12-23 14:10:01.201 100 100 E AndroidRuntime:     at com.demo.App.run(App.kt:12)',
    '12-23 14:10:01.205 100 100 E AndroidRuntime:     at com.demo.App.run(App.kt:12)',
    '12-23 14:10:01.300 100 100 I Choreographer: Skipped 2 frames',
  ].join('\n')
  const res = filterLogcat(sample, null)
  assert.equal(res.totalLines, 5)
  assert.equal(res.kept.length, 2)
  assert.match(res.kept[0], /FATAL EXCEPTION/)
  assert.match(res.kept[1], /App\.kt:12/)

  const tagged = filterLogcat(sample, 'Choreographer')
  assert.equal(tagged.kept.length, 1)
  assert.match(tagged.kept[0], /Skipped 2 frames/)
})

test('CLI supports --help and rejects invalid suite names or path traversal in isolated root', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'chariot-test-'))
  try {
    const modelDir = path.join(tmp, 'models')
    const chariotDir = path.join(modelDir, 'chariot')
    const projectDir = path.join(tmp, 'repo')
    fs.mkdirSync(path.join(modelDir, 'state'), { recursive: true })
    fs.mkdirSync(path.join(modelDir, 'bin'), { recursive: true })
    fs.mkdirSync(path.join(modelDir, 'tmp'), { recursive: true })
    fs.mkdirSync(path.join(chariotDir, 'suites'), { recursive: true })
    fs.mkdirSync(projectDir, { recursive: true })
    fs.writeFileSync(path.join(modelDir, 'bin', 'control.ps1'), '')
    fs.copyFileSync(runPath, path.join(chariotDir, 'run.cjs'))
    fs.copyFileSync(path.resolve(__dirname, '..', 'chariot', 'reporter.cjs'), path.join(chariotDir, 'reporter.cjs'))
    const isolatedRun = path.join(chariotDir, 'run.cjs')

    const helpRes = spawnSync(process.execPath, [isolatedRun, '--help'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(helpRes.status, 0)
    assert.match(helpRes.stdout, /ocr FILE \[--pages/)

    const trav = spawnSync(process.execPath, [isolatedRun, 'new', 'project:../bad'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(trav.status, 2)

    const init = spawnSync(process.execPath, [isolatedRun, 'init'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(init.status, 0)
    const mk = spawnSync(process.execPath, [isolatedRun, 'new', 'project:unit'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(mk.status, 0)
    const dup = spawnSync(process.execPath, [isolatedRun, 'new', 'project:unit'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(dup.status, 2)

    const suiteFile = path.join(projectDir, '.agents', 'chariot', 'suites', 'unit.test.cjs')
    fs.writeFileSync(suiteFile, "const test = require('node:test'); const assert = require('node:assert/strict'); test('ok', () => assert.equal(1 + 1, 2));\n")
    const cleanEnv = { ...process.env }
    delete cleanEnv.NODE_TEST_CONTEXT
    const run = spawnSync(process.execPath, [isolatedRun, 'run', 'project:unit', '--no-ai'], { encoding: 'utf8', cwd: projectDir, env: cleanEnv })
    assert.equal(run.status, 0, run.stdout + '\n' + run.stderr)
    assert.match(run.stdout, /project:unit PASS/)

    const badOcr = spawnSync(process.execPath, [isolatedRun, 'ocr', 'missing.xyz'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(badOcr.status, 2)

    const statusOff = spawnSync(process.execPath, [isolatedRun, 'status', '--compact'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(statusOff.status, 0)
    assert.equal(statusOff.stdout.trim(), 'AI: off')

    fs.writeFileSync(path.join(modelDir, 'state', 'circe-process.json'), JSON.stringify({ id: process.pid }))
    fs.writeFileSync(path.join(modelDir, 'state', 'chariot-embed.json'), JSON.stringify({ pid: process.pid, port: 18090 }))
    const statusOn = spawnSync(process.execPath, [isolatedRun, 'status', '--compact'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(statusOn.status, 0)
    assert.equal(statusOn.stdout.trim(), 'AI: circe+embed')

    const logFile = path.join(projectDir, 'sample.log')
    fs.writeFileSync(logFile, '12-23 14:10:01.200 100 100 E AndroidRuntime: FATAL EXCEPTION: main\n')
    const logRes = spawnSync(process.execPath, [isolatedRun, 'logcat', '--file', logFile, '--no-ai'], { encoding: 'utf8', cwd: projectDir })
    assert.equal(logRes.status, 0)
    assert.match(logRes.stdout, /FATAL EXCEPTION: main/)
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true })
  }
})
