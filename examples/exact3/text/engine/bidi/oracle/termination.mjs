import fs from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'

// Bound only execution of the single one-element search. Loading,
// compiling and instantiating a module are outside the measured call.
async function search(file) {
    const { instance } = await WebAssembly.instantiate(fs.readFileSync(file))
    const api = instance.exports
    const result = api.memory.grow(1) * 65536
    const run = api.laser_test_te_word_termination
    assert.equal(typeof run, 'function')
    const status = vm.runInNewContext('run(result)', { run, result }, { timeout: 3000 })
    assert.equal(status, 0)
    assert.equal(new Uint8Array(api.memory.buffer)[result], 1)
}

await search('replay.wasm')
await assert.rejects(search('stuck.wasm'), { code: 'ERR_SCRIPT_EXECUTION_TIMEOUT' })
console.log('single_word_nontermination')
