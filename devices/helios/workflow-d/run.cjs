'use strict'

const fs = require('node:fs')
const path = require('node:path')
const { pathToFileURL } = require('node:url')
const { spawnSync } = require('node:child_process')
const { randomUUID } = require('node:crypto')
const { stripVTControlCharacters } = require('node:util')

const root = path.dirname(__dirname)
const suites = path.join(__dirname, 'suites')
const runs = path.join(__dirname, 'runs')
const control = path.join(root, 'bin', 'control.ps1')
const help = 'workflow-d skill | research TERM | find TERM [DIR] | diagnose FILE | list | new NAME | run NAME [--no-ai] | show [ID] | explain ID'

function suitePath(name) {
  if (!/^[a-z][a-z0-9_-]{0,47}$/.test(name ?? '')) throw Error(help)
  return path.join(suites, name + '.test.cjs')
}

function save(file, data) {
  const temp = file + '.' + randomUUID() + '.tmp'
  fs.writeFileSync(temp, JSON.stringify(data, null, 2) + '\n', { flag: 'wx' })
  fs.renameSync(temp, file)
}

function execute(name) {
  const file = suitePath(name)
  if (!fs.existsSync(file)) throw Error('Unknown suite. Use workflow-d list.')
  const started = new Date().toISOString()
  const id = started.replace(/[-:.]/g, '') + '-' + randomUUID().slice(0, 8)
  const reporter = pathToFileURL(path.join(__dirname, 'reporter.cjs')).href
  const result = spawnSync(process.execPath, ['--test', '--test-reporter=' + reporter, file], {
    cwd: __dirname, windowsHide: true, encoding: 'utf8', timeout: 300000,
    env: { ...process.env, TEMP: path.join(root, 'tmp'), TMP: path.join(root, 'tmp') }
  })
  const record = { id, name, started, finished: new Date().toISOString(), testExit: result.status }
  let report
  try { report = JSON.parse(result.stdout) } catch { /* No complete report. */ }
  if (!report?.counts || ![0, 1].includes(result.status) || report.success !== (result.status === 0)) {
    record.error = result.error?.code ?? 'Missing or inconsistent test report'
    record.exit = 2
  } else {
    Object.assign(record, report)
    const { passed, failed, cancelled, skipped, todo } = report.counts
    record.exit = failed || cancelled || !report.success ? 1 : !passed || skipped || todo ? 2 : 0
  }
  save(path.join(runs, id + '.json'), record)
  return record
}

function load(id) {
  if (!id) id = fs.readdirSync(runs).filter(f => f.endsWith('.json')).sort().at(-1)?.slice(0, -5)
  if (!/^\d{8}T\d{9}Z-[a-f0-9]{8}$/.test(id ?? '')) throw Error('No matching receipt.')
  return JSON.parse(fs.readFileSync(path.join(runs, id + '.json'), 'utf8'))
}

function display(record) {
  console.log(record.id, record.name, ['PASS', 'FAIL', 'INCOMPLETE'][record.exit])
  if (record.error) return console.log(record.error)
  const { passed, failed, cancelled, skipped, todo } = record.counts
  console.log({ passed, failed, cancelled, skipped, todo, testExit: record.testExit })
  for (const failure of record.failures) console.log(JSON.stringify(failure))
  for (const item of record.skipped ?? []) console.log('Skipped:', JSON.stringify(item))
}

function ask(agent, input) {
  const reply = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-File',
    control, agent, 'summarize'], {
    input: JSON.stringify(input).slice(0, 5900), encoding: 'utf8', windowsHide: true, cwd: root, timeout: 240000
  })
  const note = stripVTControlCharacters(reply.stdout ?? '').trim()
  if (reply.status !== 0 || !note) {
    console.error('Local model unavailable. Check circe status and phaethon status.')
    return false
  }
  console.log(agent + ' suggestion:', note)
  return true
}

function explain(record) {
  if (record.exit !== 1) return
  const input = { counts: record.counts, failures: record.failures.slice(0, 4).map(f => ({
    name: f.name.slice(0, 150), reason: f.reason, line: f.line
  })) }
  if (!ask('phaethon', input)) console.error('Retry with workflow-d explain ' + record.id)
}

function research(term) {
  const result = spawnSync('git', ['grep', '-n', '-I', '-i', '-F', '-e', term, '--', '.'],
    { windowsHide: true, encoding: 'utf8', timeout: 30000, maxBuffer: 4 * 1024 * 1024 })
  if (result.status === 1) return console.log('No matches in tracked files.')
  if (result.status !== 0) throw Error('Search failed. Run inside a Git checkout with a narrower term.')
  const matches = result.stdout.trimEnd().split(/\r?\n/).slice(0, 16).map(line => line.slice(0, 250))
  if (!ask('circe', { term, matches })) process.exitCode = 2
}

function findFiles(term, dir) {
  const clean = (term ?? '').trim()
  if (!clean || clean.length > 120 || clean.startsWith('-') || clean.includes('..') || /[\\/*?<>"|!;:\^]/.test(clean)) {
    throw Error('Invalid search term. Use a plain filename fragment without path or operator characters.')
  }
  const searchDir = dir ? path.resolve(dir) : null
  if (searchDir && (!fs.existsSync(searchDir) || !fs.statSync(searchDir).isDirectory())) {
    throw Error('Search directory does not exist.')
  }
  const esExe = path.join(root, 'tools', 'es', 'es.exe')
  if (fs.existsSync(esExe)) {
    const args = ['-n', '20', '-sort', 'name']
    if (searchDir) args.push('-path', searchDir)
    args.push(clean)
    const es = spawnSync(esExe, args, { windowsHide: true, encoding: 'utf8', timeout: 10000 })
    if (es.status === 0 && !es.error) {
      const lines = (es.stdout ?? '').trim().split(/\r?\n/).filter(Boolean)
      console.log(lines.length ? lines.join('\n') : 'No matches.')
      return
    }
    console.error('Warning: Everything CLI unavailable; falling back to directory walk.')
  }
  const base = searchDir ?? process.cwd()
  const needle = clean.toLowerCase()
  const skip = new Set(['.git', 'node_modules', 'target', 'dist', 'build', '.venv', '__pycache__'])
  const deadline = Date.now() + 10000
  const stack = [base]
  const matches = []
  let truncated = false
  let timedOut = false
  while (stack.length) {
    if (Date.now() > deadline) { timedOut = true; break }
    const current = stack.pop()
    let entries
    try { entries = fs.readdirSync(current, { withFileTypes: true }) } catch { continue }
    for (const entry of entries) {
      if (entry.isSymbolicLink()) continue
      const full = path.join(current, entry.name)
      if (entry.isDirectory()) {
        if (!skip.has(entry.name)) stack.push(full)
      } else if (entry.name.toLowerCase().includes(needle)) {
        matches.push(full)
        if (matches.length >= 20) { truncated = true; break }
      }
    }
    if (truncated) break
  }
  console.log(matches.length ? matches.join('\n') : 'No matches.')
  if (truncated) console.log('Warning: Stopped at 20 matches. Narrow the term or directory.')
  if (timedOut) console.log('Warning: Directory walk reached the 10-second limit.')
}

function diagnose(file) {
  const fd = fs.openSync(file, 'r')
  try {
    const stat = fs.fstatSync(fd)
    if (!stat.isFile()) throw Error('Expected a regular UTF-8 log file.')
    const bytes = Buffer.alloc(Math.min(4096, stat.size))
    fs.readSync(fd, bytes, 0, bytes.length, stat.size - bytes.length)
    const excerpt = stripVTControlCharacters(bytes.toString('utf8')).trim()
    if (!excerpt) throw Error('Empty log.')
    if (!ask('phaethon', { excerpt })) process.exitCode = 2
  } finally {
    fs.closeSync(fd)
  }
}

function main(args) {
  const [action, name, option] = args
  if (!action || action === '--help') return console.log(help)
  if (!fs.existsSync(path.join(root, 'state')) || !fs.existsSync(control)) {
    throw Error('Install under the private model directory before running.')
  }
  fs.mkdirSync(runs, { recursive: true })
  if (action === 'skill' && !name) {
    console.log(fs.readFileSync(path.join(__dirname, 'SKILL.md'), 'utf8'))
  } else if (action === 'research' && args.length === 2 && name.trim()) {
    research(name)
  } else if (action === 'find' && (args.length === 2 || args.length === 3) && name.trim()) {
    findFiles(name, option)
  } else if (action === 'diagnose' && args.length === 2) {
    diagnose(name)
  } else if (action === 'list' && !name) {
    for (const file of fs.readdirSync(suites)) {
      if (file.endsWith('.test.cjs')) console.log(file.slice(0, -9))
    }
  } else if (action === 'new' && args.length === 2) {
    const file = suitePath(name)
    fs.writeFileSync(file, "const test = require('node:test')\nconst assert = require('node:assert/strict')\n\ntest.todo('Add a real check')\n", { flag: 'wx' })
    console.log(file)
  } else if (action === 'run' && name && (args.length === 2 || (args.length === 3 && option === '--no-ai'))) {
    const record = execute(name)
    process.exitCode = record.exit
    display(record)
    if (!option) explain(record)
  } else if ((action === 'show' && args.length <= 2) || (action === 'explain' && args.length === 2)) {
    const record = load(name)
    display(record)
    if (action === 'explain') explain(record)
  } else throw Error(help)
}

try { main(process.argv.slice(2)) } catch (error) {
  console.error(error.message)
  process.exitCode = 2
}
