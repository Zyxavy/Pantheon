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
const help = 'chariot skill | status [--compact] | research TERM | research --index | research --semantic QUESTION [--json] | research --keywords TERMS [--json] | research --stop-embed | find TERM [DIR] | screen PROMPT [IMAGE] | voice FILE [--accurate] | voice --record [SEC] [--accurate] | ocr FILE [--pages START[-END]] | review [staged|working|branch] | logcat [--file LOG] [--filter TAG] [--no-ai] | diagnose FILE | init | list | new [project:]NAME | run NAME [--no-ai] | show [ID] | explain ID'

const validName = /^[a-z][a-z0-9_-]{0,47}$/

function projectRoot() {
  const git = spawnSync('git', ['rev-parse', '--show-toplevel'], {
    encoding: 'utf8', windowsHide: true, timeout: 5000
  })
  if (git.status === 0) return path.resolve(git.stdout.trimEnd())
  for (let dir = process.cwd(); ; dir = path.dirname(dir)) {
    if (fs.existsSync(path.join(dir, '.git'))) throw Error('Cannot resolve Git root.')
    if (fs.existsSync(path.join(dir, '.agents', 'chariot', 'suites'))) return dir
    if (dir === path.dirname(dir)) return process.cwd()
  }
}

function projectSuites(dir, create = false) {
  for (const part of ['.agents', 'chariot', 'suites']) {
    dir = path.join(dir, part)
    let stat = fs.lstatSync(dir, { throwIfNoEntry: false })
    if (!stat && create) {
      fs.mkdirSync(dir)
      stat = fs.lstatSync(dir)
    }
    if (!stat) return null
    if (!stat.isDirectory()) throw Error('Expected a real directory at ' + dir)
  }
  return dir
}

function suitePath(name, project) {
  const local = name.startsWith('project:')
  const base = local ? name.slice(8) : name
  if (!validName.test(base)) throw Error(help)
  const dir = local ? projectSuites(project) : suites
  if (!dir) throw Error('Run chariot init before adding project suites.')
  return path.join(dir, base + '.test.cjs')
}

function listSuites(dir, prefix = '') {
  for (const file of fs.readdirSync(dir, { withFileTypes: true })) {
    const base = file.name.slice(0, -9)
    if (file.isFile() && file.name.endsWith('.test.cjs') && validName.test(base)) {
      console.log(prefix + base)
    }
  }
}

function save(file, data) {
  const temp = file + '.' + randomUUID() + '.tmp'
  fs.writeFileSync(temp, JSON.stringify(data, null, 2) + '\n', { flag: 'wx' })
  fs.renameSync(temp, file)
}

function execute(name) {
  const project = projectRoot()
  const file = suitePath(name, project)
  if (!fs.lstatSync(file, { throwIfNoEntry: false })?.isFile()) throw Error('Unknown suite. Use chariot list.')
  const started = new Date().toISOString()
  const id = started.replace(/[-:.]/g, '') + '-' + randomUUID().slice(0, 8)
  const reporter = pathToFileURL(path.join(__dirname, 'reporter.cjs')).href
  const result = spawnSync(process.execPath, ['--test', '--test-reporter=' + reporter, file], {
    cwd: name.startsWith('project:') ? project : __dirname, windowsHide: true, encoding: 'utf8', timeout: 300000,
    env: { ...process.env, TEMP: path.join(root, 'tmp'), TMP: path.join(root, 'tmp') }
  })
  const record = { id, name, project, started, finished: new Date().toISOString(), testExit: result.status }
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
  if (!id) {
    const project = projectRoot()
    const files = fs.readdirSync(runs).filter(f => /^\d{8}T\d{9}Z-[a-f0-9]{8}\.json$/.test(f))
    for (const file of files.sort().reverse()) {
      const record = load(file.slice(0, -5))
      if (record.project === project) return record
    }
    throw Error('No receipt here. Use chariot show ID for a specific run.')
  }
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

function ask(agent, input, action = 'summarize') {
  const payload = typeof input === 'string' ? input.slice(0, 5900) : JSON.stringify(input).slice(0, 5900)
  const reply = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-File',
    control, agent, action], {
    input: payload, encoding: 'utf8', windowsHide: true, cwd: root, timeout: 240000
  })
  const note = stripVTControlCharacters(reply.stdout ?? '').trim()
  if (reply.status !== 0 || !note) {
    console.error('Local model unavailable. Check circe status and phaethon status.')
    return false
  }
  console.log(agent + (action === 'review' ? ' review:' : ' suggestion:'), note)
  return true
}

function explain(record) {
  if (record.exit !== 1) return
  const input = { counts: record.counts, failures: record.failures.slice(0, 4).map(f => ({
    name: f.name.slice(0, 150), reason: f.reason, line: f.line
  })) }
  if (!ask('phaethon', input)) console.error('Retry with chariot explain ' + record.id)
}

function research(term) {
  const result = spawnSync('git', ['grep', '-n', '-I', '-i', '-F', '-e', term, '--', '.'],
    { windowsHide: true, encoding: 'utf8', timeout: 30000, maxBuffer: 4 * 1024 * 1024 })
  if (result.status === 1) return console.log('No matches in tracked files.')
  if (result.status !== 0) throw Error('Search failed. Run inside a Git checkout with a narrower term.')
  const matches = result.stdout.trimEnd().split(/\r?\n/).slice(0, 16).map(line => line.slice(0, 250))
  if (!ask('circe', { term, matches })) process.exitCode = 2
}

function validateFindTerm(term) {
  const clean = (term ?? '').trim()
  if (!clean || clean.length > 120 || clean.startsWith('-') || clean.includes('..') || /[\\/*?<>"|!;:\^]/.test(clean)) {
    throw Error('Invalid search term. Use a plain filename fragment without path or operator characters.')
  }
  return clean
}

function findFiles(term, dir) {
  const clean = validateFindTerm(term)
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

function inspectScreen(prompt, imageArg) {
  const cleanPrompt = (prompt ?? '').trim()
  if (!cleanPrompt || cleanPrompt.length > 2000) throw Error('Provide a concise question for screen inspection.')
  const tmpDir = path.join(root, 'tmp')
  fs.mkdirSync(tmpDir, { recursive: true })
  const ext = imageArg ? path.extname(imageArg).toLowerCase() : '.png'
  if (!['.png', '.jpg', '.jpeg', '.webp'].includes(ext)) throw Error('Supported image formats: .png, .jpg, .jpeg, .webp')
  const tempImg = path.join(tmpDir, 'screen-' + randomUUID() + ext)
  try {
    if (imageArg) {
      if (!fs.existsSync(imageArg) || !fs.statSync(imageArg).isFile()) throw Error('Image file not found.')
      fs.copyFileSync(imageArg, tempImg)
    } else {
      const devs = spawnSync('adb', ['devices'], { windowsHide: true, encoding: 'utf8', timeout: 10000 })
      if (devs.error || devs.status !== 0) throw Error('ADB unavailable. Connect an authorized device or pass an image file path.')
      const online = (devs.stdout ?? '').split(/\r?\n/).slice(1).map(l => l.trim()).filter(l => /\tdevice$/.test(l))
      if (online.length !== 1) throw Error(`Expected 1 authorized ADB device, found ${online.length}. Connect one device or pass an image file path.`)
      const cap = spawnSync('adb', ['exec-out', 'screencap', '-p'], { windowsHide: true, timeout: 15000, maxBuffer: 25 * 1024 * 1024 })
      if (cap.error || cap.status !== 0 || !cap.stdout?.length) throw Error('Failed to capture Android screenshot via ADB.')
      fs.writeFileSync(tempImg, cap.stdout)
    }
    const reply = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-File',
      control, 'circe', 'vision', '-ImagePath', tempImg], {
      input: cleanPrompt, encoding: 'utf8', windowsHide: true, cwd: root, timeout: 240000
    })
    const note = stripVTControlCharacters(reply.stdout ?? '').trim()
    if (reply.status !== 0 || !note) {
      const err = stripVTControlCharacters(reply.stderr ?? '').trim()
      console.error(err || 'Local vision model unavailable. Check circe status and mmproj-Qwen3.5-4B.gguf.')
      process.exitCode = 2
      return
    }
    console.log('circe vision:', note)
  } finally {
    try { if (fs.existsSync(tempImg)) fs.unlinkSync(tempImg) } catch {}
  }
}

function transcribeVoice(args) {
  const accurate = args.includes('--accurate')
  const pos = args.filter(a => a !== '--accurate')
  if (!pos.length || pos.length > 2 || (pos.length === 2 && pos[0] !== '--record')) {
    throw Error('Use chariot voice FILE [--accurate] or chariot voice --record [SEC] [--accurate].')
  }
  const [target, secArg] = pos
  const whisperDir = path.join(root, 'tools', 'whisper')
  const whisperExe = path.join(whisperDir, 'whisper-cli.exe')
  const modelName = accurate ? 'ggml-large-v3-turbo-q5_0.bin' : 'ggml-base.en-q5_1.bin'
  const modelFile = path.join(whisperDir, modelName)
  if (!fs.existsSync(whisperExe) || !fs.existsSync(modelFile)) {
    throw Error(`Install whisper-cli.exe and ${modelName} under tools\\whisper first.`)
  }
  const tmpDir = path.join(root, 'tmp')
  fs.mkdirSync(tmpDir, { recursive: true })
  let wavPath = target
  let cleanup = false
  if (target === '--record') {
    const secs = secArg ? Number(secArg) : 8
    if (!Number.isInteger(secs) || secs < 1 || secs > 60) {
      throw Error('Recording duration must be an integer from 1 to 60 seconds.')
    }
    wavPath = path.join(tmpDir, 'voice-' + randomUUID() + '.wav')
    cleanup = true
    const ps = `
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; using System.Text; public class Rec { [DllImport("winmm.dll")] public static extern int mciSendString(string c, StringBuilder b, int l, IntPtr h); }'
[void][Rec]::mciSendString('open new Type waveaudio Alias mic', $null, 0, [IntPtr]::Zero)
[void][Rec]::mciSendString('set mic time format ms bitspersample 16 channels 1 samplespersec 16000', $null, 0, [IntPtr]::Zero)
[void][Rec]::mciSendString('record mic', $null, 0, [IntPtr]::Zero)
Start-Sleep -Seconds ${secs}
[void][Rec]::mciSendString('stop mic', $null, 0, [IntPtr]::Zero)
[void][Rec]::mciSendString('save mic "${wavPath.replace(/'/g, "''")}"', $null, 0, [IntPtr]::Zero)
[void][Rec]::mciSendString('close mic', $null, 0, [IntPtr]::Zero)
`
    console.error(`Recording ${secs}s from microphone...`)
    const rec = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', ps], {
      windowsHide: true, encoding: 'utf8', timeout: (secs + 15) * 1000
    })
    if (rec.status !== 0 || !fs.existsSync(wavPath) || fs.statSync(wavPath).size < 100) {
      throw Error('Microphone recording failed. Confirm a recording device is available or pass a WAV file.')
    }
  } else {
    if (!fs.existsSync(wavPath) || !fs.statSync(wavPath).isFile()) throw Error('Audio file not found.')
  }
  try {
    const lang = accurate ? 'auto' : 'en'
    const res = spawnSync(whisperExe, ['-m', modelFile, '-t', '8', '-np', '-nt', '-l', lang, '-f', wavPath], {
      cwd: whisperDir, windowsHide: true, encoding: 'utf8', timeout: 120000
    })
    if (res.error || res.status !== 0) {
      throw Error('Whisper transcription failed: ' + (res.stderr || res.error?.message || 'unknown error').trim())
    }
    const text = stripVTControlCharacters(res.stdout ?? '').replace(/\s+/g, ' ').trim()
    if (!text) throw Error('No speech detected.')
    console.log(text)
    if (target === '--record') {
      spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', 'Set-Clipboard -Value $input'], {
        input: text, windowsHide: true, encoding: 'utf8', timeout: 5000
      })
    }
  } finally {
    if (cleanup) { try { if (fs.existsSync(wavPath)) fs.unlinkSync(wavPath) } catch {} }
  }
}

function parsePageRange(spec) {
  if (!spec) return { start: 1, end: 10 }
  const m = /^(\d+)(?:-(\d+))?$/.exec(spec.trim())
  if (!m) throw Error('Invalid --pages range. Use N or START-END (for example 1-5).')
  const start = Number(m[1])
  const end = m[2] ? Number(m[2]) : start
  if (start < 1 || end < start || end - start + 1 > 20) {
    throw Error('Page range must be positive and at most 20 pages per call.')
  }
  return { start, end }
}

function runGlmOcr(mtmdExe, modelFile, mmprojFile, imagePath, gpuBusy) {
  const args = ['-m', modelFile, '--mmproj', mmprojFile, '--image', imagePath, '--temp', '0', '-n', '2048', '-p', 'Text Recognition:']
  if (gpuBusy) args.push('--device', 'none', '--no-mmproj-offload')
  const res = spawnSync(mtmdExe, args, {
    cwd: path.join(root, 'runtime'), windowsHide: true, encoding: 'utf8', timeout: 180000, maxBuffer: 8 * 1024 * 1024
  })
  if (res.error || res.status !== 0) {
    throw Error('OCR failed: ' + (res.stderr || res.error?.message || 'unknown error').trim().slice(0, 300))
  }
  return stripVTControlCharacters(res.stdout ?? '').trim()
}

function ocrDocument(args) {
  let fileArg = null
  let pagesSpec = null
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--pages' && args[i + 1]) { pagesSpec = args[++i] }
    else if (!fileArg && !args[i].startsWith('-')) { fileArg = args[i] }
    else throw Error('Use chariot ocr FILE [--pages START[-END]].')
  }
  if (!fileArg || !fs.existsSync(fileArg) || !fs.statSync(fileArg).isFile()) {
    throw Error('Document or image file not found. Pass a PDF, PNG, JPG, or WebP file.')
  }
  const ext = path.extname(fileArg).toLowerCase()
  if (!['.pdf', '.png', '.jpg', '.jpeg', '.webp'].includes(ext)) {
    throw Error('Supported OCR formats: .pdf, .png, .jpg, .jpeg, .webp')
  }
  const ocrDir = path.join(root, 'tools', 'ocr')
  const modelFile = path.join(ocrDir, 'GLM-OCR-Q8_0.gguf')
  const mmprojFile = path.join(ocrDir, 'mmproj-GLM-OCR-Q8_0.gguf')
  const mtmdExe = path.join(root, 'runtime', 'llama-mtmd-cli.exe')
  if (!fs.existsSync(mtmdExe) || !fs.existsSync(modelFile) || !fs.existsSync(mmprojFile)) {
    throw Error('Install GLM-OCR-Q8_0.gguf and mmproj-GLM-OCR-Q8_0.gguf under tools\\ocr first.')
  }
  const gpuBusy = fs.existsSync(path.join(root, 'state', 'circe-process.json')) ||
    fs.existsSync(path.join(root, 'state', 'phaethon-process.json'))
  const tmpDir = path.join(root, 'tmp')
  fs.mkdirSync(tmpDir, { recursive: true })

  if (ext === '.pdf') {
    const { start, end } = parsePageRange(pagesSpec)
    const workDir = path.join(tmpDir, 'ocr-pdf-' + randomUUID())
    fs.mkdirSync(workDir, { recursive: true })
    try {
      const prefix = path.join(workDir, 'page')
      const render = spawnSync('pdftoppm', ['-png', '-r', '180', '-f', String(start), '-l', String(end), fileArg, prefix], {
        windowsHide: true, encoding: 'utf8', timeout: 120000
      })
      if (render.error || render.status !== 0) {
        throw Error('PDF rasterization failed. Install Poppler (pdftoppm) on PATH or pass PNG page images.')
      }
      const pages = fs.readdirSync(workDir)
        .filter(f => /^page-\d+\.png$/i.test(f))
        .sort((a, b) => Number(a.match(/\d+/)[0]) - Number(b.match(/\d+/)[0]))
      if (!pages.length) throw Error('No PDF pages matched the requested range.')
      const parts = []
      for (const page of pages) {
        const num = Number(page.match(/\d+/)[0])
        const text = runGlmOcr(mtmdExe, modelFile, mmprojFile, path.join(workDir, page), gpuBusy)
        parts.push(pages.length > 1 ? `<!-- Page ${num} -->\n${text}` : text)
      }
      console.log(parts.join('\n\n'))
    } finally {
      try { fs.rmSync(workDir, { recursive: true, force: true }) } catch {}
    }
    return
  }

  const tempImg = path.join(tmpDir, 'ocr-' + randomUUID() + ext)
  fs.copyFileSync(fileArg, tempImg)
  try {
    const text = runGlmOcr(mtmdExe, modelFile, mmprojFile, tempImg, gpuBusy)
    if (!text) throw Error('OCR returned empty output.')
    console.log(text)
  } finally {
    try { if (fs.existsSync(tempImg)) fs.unlinkSync(tempImg) } catch {}
  }
}

function reviewDiff(scope = 'staged') {
  const gitArgs = scope === 'staged' ? ['diff', '--cached', '--no-color']
    : scope === 'working' ? ['diff', '--no-color']
    : scope === 'branch' ? ['diff', 'HEAD~1..HEAD', '--no-color']
    : null
  if (!gitArgs) throw Error('Use chariot review [staged|working|branch].')
  const stat = spawnSync('git', [...gitArgs, '--stat'], { windowsHide: true, encoding: 'utf8', timeout: 15000 })
  if (stat.status !== 0) throw Error('Git diff failed. Run inside a Git checkout.')
  const diff = spawnSync('git', gitArgs, { windowsHide: true, encoding: 'utf8', timeout: 15000, maxBuffer: 4 * 1024 * 1024 })
  const raw = stripVTControlCharacters(diff.stdout ?? '').trim()
  if (!raw) {
    console.log(`No ${scope} diff to review.`)
    return
  }
  console.log(stat.stdout.trim())
  const excerpt = raw.slice(0, 5600)
  const suffix = raw.length > 5600 ? `\n[Truncated: ${raw.length - 5600} chars omitted]` : ''
  if (!ask('phaethon', excerpt + suffix, 'review')) process.exitCode = 2
}

function filterLogcat(raw, tag) {
  const lines = stripVTControlCharacters(raw).split(/\r?\n/)
  const seen = new Set()
  const kept = []
  const rx = tag ? new RegExp(tag.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'i')
    : /(FATAL EXCEPTION|AndroidRuntime|Exception|Error|ANR in|E\/|F\/|Caused by:|^\s+at\s+)/
  for (const line of lines) {
    const clean = line.trimEnd()
    if (!clean || !rx.test(clean)) continue
    const norm = clean.replace(/^\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2}\.\d+\s+\d+\s+\d+\s+/, '')
    if (seen.has(norm)) continue
    seen.add(norm)
    kept.push(clean.slice(0, 220))
    if (kept.length >= 45) break
  }
  return { totalLines: lines.length, kept }
}

function triageLogcat(args) {
  let file = null
  let tag = null
  let noAi = false
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--file' && args[i + 1]) { file = args[++i] }
    else if (args[i] === '--filter' && args[i + 1]) { tag = args[++i] }
    else if (args[i] === '--no-ai') { noAi = true }
    else throw Error('Use chariot logcat [--file LOG] [--filter TAG] [--no-ai].')
  }
  let raw
  if (file) {
    if (!fs.existsSync(file) || !fs.statSync(file).isFile()) throw Error('Logcat file not found.')
    raw = fs.readFileSync(file, 'utf8')
  } else {
    const devs = spawnSync('adb', ['devices'], { windowsHide: true, encoding: 'utf8', timeout: 10000 })
    if (devs.error || devs.status !== 0) throw Error('ADB unavailable. Connect an authorized device or pass --file LOG.')
    const online = (devs.stdout ?? '').split(/\r?\n/).slice(1).map(l => l.trim()).filter(l => /\tdevice$/.test(l))
    if (online.length !== 1) throw Error(`Expected 1 authorized ADB device, found ${online.length}. Connect one device or pass --file LOG.`)
    const cap = spawnSync('adb', ['logcat', '-d', '-t', '400', '-v', 'brief', '*:W'], {
      windowsHide: true, encoding: 'utf8', timeout: 15000, maxBuffer: 4 * 1024 * 1024
    })
    if (cap.error || cap.status !== 0) throw Error('Failed to read logcat from ADB.')
    raw = cap.stdout ?? ''
  }
  const { totalLines, kept } = filterLogcat(raw, tag)
  console.log(`Logcat filtered: ${kept.length} unique error lines from ${totalLines} lines.`)
  if (!kept.length) return console.log('No matching crash or error lines found.')
  if (noAi) return console.log(kept.join('\n'))
  if (!ask('phaethon', { logcat: kept.join('\n').slice(0, 4200) })) process.exitCode = 2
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

function isPidAlive(pid) {
  if (!Number.isInteger(pid) || pid <= 0) return false
  try {
    process.kill(pid, 0)
    return true
  } catch (err) {
    return err.code === 'EPERM'
  }
}

function readServiceState(stateDir, file, pidKey) {
  const full = path.join(stateDir, file)
  if (!fs.existsSync(full)) return { active: false, pid: null }
  try {
    const data = JSON.parse(fs.readFileSync(full, 'utf8'))
    const pid = Number(data[pidKey])
    return { active: isPidAlive(pid), pid }
  } catch {
    return { active: false, pid: null }
  }
}

function showStatus(compact = false) {
  const stateDir = path.join(root, 'state')
  const services = [
    ['circe', readServiceState(stateDir, 'circe-process.json', 'id')],
    ['phaethon', readServiceState(stateDir, 'phaethon-process.json', 'id')],
    ['embed', readServiceState(stateDir, 'chariot-embed.json', 'pid')],
  ]
  if (compact) {
    const active = services.filter(([, s]) => s.active).map(([name]) => name)
    console.log(active.length ? `AI: ${active.join('+')}` : 'AI: off')
    return
  }
  for (const [name, s] of services) {
    console.log(s.active ? `${name}: on (PID ${s.pid})` : `${name}: off`)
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
  } else if (action === 'status' && (args.length === 1 || (args.length === 2 && name === '--compact'))) {
    showStatus(name === '--compact')
  } else if (action === 'research' && (
    ((name === '--index' || name === '--stop-embed') && args.length === 2) ||
    (['--semantic', '--keywords'].includes(name) && (args.length === 3 || (args.length === 4 && args[3] === '--json')) && option.trim())
  )) {
    const search = path.join(__dirname, 'chariot-search.exe')
    if (!fs.existsSync(search)) throw Error('Install chariot-search.exe beside run.cjs for ranked search.')
    const result = spawnSync(search, args.slice(1), { stdio: 'inherit', windowsHide: true })
    if (result.error) throw result.error
    if (result.status !== 0) process.exitCode = 2
  } else if (action === 'research' && args.length === 2 && name.trim()) {
    research(name)
  } else if (action === 'find' && (args.length === 2 || args.length === 3) && name.trim()) {
    findFiles(name, option)
  } else if (action === 'screen' && (args.length === 2 || args.length === 3) && name.trim()) {
    inspectScreen(name, option)
  } else if (action === 'voice') {
    transcribeVoice(args.slice(1))
  } else if (action === 'ocr') {
    ocrDocument(args.slice(1))
  } else if (action === 'review' && args.length <= 2) {
    reviewDiff(name || 'staged')
  } else if (action === 'logcat') {
    triageLogcat(args.slice(1))
  } else if (action === 'diagnose' && args.length === 2) {
    diagnose(name)
  } else if (action === 'init' && args.length === 1) {
    console.log(projectSuites(projectRoot(), true))
  } else if (action === 'list' && args.length === 1) {
    listSuites(suites)
    const dir = projectSuites(projectRoot())
    if (dir) listSuites(dir, 'project:')
  } else if (action === 'new' && args.length === 2) {
    const file = suitePath(name, projectRoot())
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

if (require.main === module) {
  try { main(process.argv.slice(2)) } catch (error) {
    console.error(error.message)
    process.exitCode = 2
  }
} else {
  module.exports = { filterLogcat, parsePageRange, validateFindTerm }
}
