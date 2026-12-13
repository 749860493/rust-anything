import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import test from 'node:test'

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const script = path.join(root, 'scripts/npm-packages.mjs')
const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8')
const version = cargo.match(/^version = "(.*)"/m)?.[1]
assert.ok(version, 'Cargo.toml must declare a package version')

const platforms = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64']

function fixture(t, missing = null) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'npm-packages-'))
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }))
  const binDir = path.join(temp, 'in')
  const outDir = path.join(temp, 'out')
  fs.mkdirSync(binDir)
  fs.mkdirSync(outDir)
  fs.writeFileSync(path.join(outDir, 'previous-package'), 'previous build\n')
  for (const key of platforms) {
    if (missing === null || key === missing) continue
    const exe = key.startsWith('win32-') ? 'rust-anything.exe' : 'rust-anything'
    const dir = path.join(binDir, `npm-${key}`)
    fs.mkdirSync(dir)
    fs.writeFileSync(path.join(dir, exe), `binary for ${key}\n`)
  }
  return { binDir, outDir }
}

function run(binDir, outDir, bundle = false) {
  return spawnSync(process.execPath, [script, version, binDir, outDir, ...(bundle ? ['--bundle'] : [])], {
    cwd: root,
    encoding: 'utf8',
  })
}

for (const bundle of [false, true]) {
  for (const missing of [platforms[0], platforms.at(-1)]) {
    test(`preserves previous output when ${missing} is missing (bundle: ${bundle})`, (t) => {
      const { binDir, outDir } = fixture(t, missing)
      const result = run(binDir, outDir, bundle)

      assert.notEqual(result.status, 0)
      assert.match(result.stderr, new RegExp(`missing binary for ${missing.replace('-', '\\-')}`))
      assert.equal(fs.readFileSync(path.join(outDir, 'previous-package'), 'utf8'), 'previous build\n')
      assert.deepEqual(fs.readdirSync(outDir), ['previous-package'])
    })
  }

  test(`builds all five platform packages on retry (bundle: ${bundle})`, (t) => {
    const { binDir, outDir } = fixture(t)
    for (const key of platforms) {
      const exe = key.startsWith('win32-') ? 'rust-anything.exe' : 'rust-anything'
      const dir = path.join(binDir, `npm-${key}`)
      fs.mkdirSync(dir)
      fs.writeFileSync(path.join(dir, exe), `binary for ${key}\n`)
    }

    const result = run(binDir, outDir, bundle)
    assert.equal(result.status, 0, result.stderr)
    const mainDir = path.join(outDir, 'rust-anything')
    assert.equal(result.stdout.trim(), mainDir)
    assert.equal(fs.existsSync(path.join(outDir, 'previous-package')), false)

    for (const key of platforms) {
      const exe = key.startsWith('win32-') ? 'rust-anything.exe' : 'rust-anything'
      const packageDir = bundle ? path.join(mainDir, 'binaries', key) : path.join(outDir, `rust-anything-${key}`)
      assert.equal(fs.readFileSync(path.join(packageDir, exe), 'utf8'), `binary for ${key}\n`)
      if (!bundle) {
        assert.equal(JSON.parse(fs.readFileSync(path.join(packageDir, 'package.json'), 'utf8')).name, `rust-anything-${key}`)
        assert.ok(fs.existsSync(path.join(packageDir, 'LICENSE-MIT')))
        assert.ok(fs.existsSync(path.join(packageDir, 'README.md')))
      }
    }

    const main = JSON.parse(fs.readFileSync(path.join(mainDir, 'package.json'), 'utf8'))
    if (bundle) {
      assert.equal(main.optionalDependencies, undefined)
      assert.ok(main.files.includes('binaries'))
    } else {
      assert.deepEqual(Object.keys(main.optionalDependencies).sort(), platforms.map((key) => `rust-anything-${key}`).sort())
    }
  })
}
