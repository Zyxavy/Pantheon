'use strict'

// Only the final summary covers the whole suite. Never forward captured stdout.
module.exports = async function* (source) {
  const failures = []
  const skipped = []
  for await (const { type, data } of source) {
    if (type === 'test:pass' && (data.skip || data.todo)) {
      skipped.push({ name: data.name, reason: data.skip || data.todo })
    }
    if (type === 'test:fail') {
      const error = data.details.error
      failures.push({
        name: data.name,
        line: data.line,
        reason: String(error.cause?.message ?? error.message).slice(0, 600)
      })
    }
    if (type === 'test:summary' && !data.file) {
      yield JSON.stringify({ counts: data.counts, success: data.success, failures, skipped })
    }
  }
}
