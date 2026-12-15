import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'

const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap=Number(k.__heap_base.value)
if(heap+8192>k.memory.buffer.byteLength)k.memory.grow(1)
const memory=Buffer.from(k.memory.buffer)
memory.writeUInt32LE(heap+16,heap)
memory.writeUInt32LE(4096,heap+4)
assert.equal(k.laser_web_history_browser_probe(heap,heap+8),0)
const n=Number(memory.readBigInt64LE(heap+8))
assert.ok(n>0)
const script=memory.toString('utf8',heap+16,heap+16+n)
assert.ok(script.startsWith('<script>'))
console.log('K emitted',n,'bytes')
const launch=resolve(process.env.RUST_TREE,'tools/browser/launch.mjs')
const {suiteBrowser}=await import(pathToFileURL(launch))
const browser=await suiteBrowser('chromium')
try {
  const page=await browser.newPage()
  await page.setContent('<div role="tablist"><button role="tab">A</button><button role="tab">B</button></div>'+script)
  await page.locator('button').first().focus()
  await page.keyboard.press('ArrowRight')
  assert.equal(await page.evaluate(()=>document.activeElement.textContent),'B')
} finally {
  await browser.close()
}
