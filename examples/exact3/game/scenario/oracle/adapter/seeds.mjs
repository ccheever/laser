// A build hook for the unchanged JS check and --seeds cases. The only
// writable crate is the private scenario overlay in the scratch workspace.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { execFileSync } from 'node:child_process'
const root = resolve(process.cwd(), '../..')
let wasm
async function build() {
  const log = execFileSync('cargo', [
    'build', '--offline', '--locked', '--target', 'wasm32-unknown-unknown',
    '-p', 'exact-game-scenario', '--example', 'scenario_drive_wasm',
    '--message-format=json-render-diagnostics',
  ], {encoding:'utf8'})
  const modules = log.trim().split('\n').map(JSON.parse)
    .filter(m => m.target?.name === 'scenario_drive_wasm')
    .flatMap(m => m.filenames).filter(p => p.endsWith('.wasm'))
  assert.equal(modules.length, 1)
  wasm = modules[0]
}
