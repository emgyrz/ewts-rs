#!/usr/bin/env node
// Installs the packed npm package into a temporary project and checks that it works in Node.js, as the browser build
// too, and type-checks with TypeScript: `./check_package.mjs pkg/ewts-<version>.tgz`.

import { execFileSync } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

if (process.argv.length !== 3) {
  console.error('usage: check_package.mjs <package .tgz>')
  process.exit(2)
}
const tgz = resolve(process.argv[2])
const dir = mkdtempSync(join(tmpdir(), 'ewts-check-'))
const write = (file, text) => writeFileSync(join(dir, file), text)
const run = (cmd, ...args) => execFileSync(cmd, args, { cwd: dir, stdio: 'inherit' })

try {
  write('package.json', JSON.stringify({ name: 'check', type: 'module', private: true }))
  run('npm', 'install', '--silent', '--no-audit', '--no-fund', tgz, 'typescript@5.9.3')

  // The same code in Node.js and the browser: `init()` loads the wasm, in Node.js it does nothing.
  write('main.ts', `
    import init, { ewtsToUnicode, unicodeToEwts } from 'ewts'
    await init()
    const unicode: string = ewtsToUnicode('ka').unicode
    const ewts: string = unicodeToEwts(unicode).ewts
  `)
  for (const [module, moduleResolution] of [['esnext', 'bundler'], ['nodenext', 'nodenext']]) {
    write('tsconfig.json', JSON.stringify({
      compilerOptions: { module, moduleResolution, target: 'es2022', strict: true, noEmit: true, skipLibCheck: true },
      files: ['main.ts'],
    }))
    run('npx', 'tsc', '-p', '.')
  }

  // Node.js: ready at import.
  write('node.mjs', `
    import assert from 'node:assert/strict'
    import init, { ewtsToUnicode, unicodeToEwts } from 'ewts'

    const unicode = ewtsToUnicode('bkra shis').unicode
    assert.equal(unicodeToEwts(unicode).ewts, 'bkra shis')
    assert.deepEqual(ewtsToUnicode('kqa').warnings, [{ kind: 'NotEwts', pos: 1, len: 1, ch: 'q' }])
    await init()
    assert.equal(ewtsToUnicode('bkra shis').unicode, unicode)
  `)
  run('node', 'node.mjs')

  // The browser build, given the wasm file as `init({ module_or_path })`.
  write('web.mjs', `
    import assert from 'node:assert/strict'
    import { readFileSync } from 'node:fs'
    import { fileURLToPath } from 'node:url'
    import init, { ewtsToUnicode } from './node_modules/ewts/index.js'

    await init({ module_or_path: readFileSync(fileURLToPath(import.meta.resolve('ewts/index_bg.wasm'))) })
    assert.equal(ewtsToUnicode('kqa').unicode.length, 3)
  `)
  run('node', 'web.mjs')

  console.log('check_package.mjs: ok')
} catch (e) {
  // The command has printed its error already.
  console.error(`check_package.mjs: ${e.status === undefined ? e.message : 'failed'}`)
  process.exitCode = 1
} finally {
  rmSync(dir, { recursive: true, force: true })
}
