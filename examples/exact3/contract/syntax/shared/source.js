const assert = require("node:assert/strict")
const fs = require("node:fs")
const {execFileSync} = require("node:child_process")
const cases = [
  "", ";\n", "# a comment\n", 'sound "one.wav"\n', 'font "A" = "face.ttf"\n',
  'use A, B as C from "./module.contract"\n', 'use {A, B as C} from "pkg"\n',
  'use {/- A, B as C} from "pkg"\n', 'use {} from "pkg"\n', 'use A from "./wrong.js"\n',
  'use foo from x', 'use A', 'use {A from "missing"', 'use A as 9',
  "timeline tick", "timeline tick\ntimeline tick", "/- timeline demo\ntimeline demo\n",
  'test "MIDI"\n  tap midi "keys" 90 00 08\n  expect midi sent "synth" 90 00 08 at 0.5\n',
  'sound', 'font "A"', 'test "x"\n  bad', "shape Abc", "bogus", "enum Old", 'sound "unclosed',
  'timeline 7', 'sound "a" junk', "/- sound \"silent\"\nsound \"loud\"\n",
]
for (let n=0;n<40;n++) {
  cases.push('use T'+n+' as Alias from "./x'+n+'.contract"\ntimeline t'+n+'\nsound "x'+n+'.wav"\n')
  cases.push('timeline t'+n+'\ntimeline t'+n+'\n')
}
const expected=execFileSync("./oracle", {input:cases.join("\0")+"\0", encoding:"utf8"}).trimEnd().split("\n")
assert.equal(expected.length,cases.length)
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("source_tests.wasm"))).exports
const heap=api.memory.grow(2)*65536
function run(input,mode=0) {
  const b=Buffer.from(input)
  let data=Buffer.from(api.memory.buffer)
  for(const [off,start,count] of [[0,256,b.length],[8,64,34],[16,4096,1024]]) {
    data.writeUInt32LE(heap+start,heap+off)
    data.writeUInt32LE(count,heap+off+4)
  }
  b.copy(data,heap+256)
  assert.equal(api.laser_cs_probe_source(heap,mode,heap+8,heap+16,heap+32),0,input.toString())
  data=Buffer.from(api.memory.buffer)
  const status=data.readUInt32LE(heap+32)
  const s=new Uint32Array(api.memory.buffer,heap+64,34)
  const word=(i,n)=>data.toString("utf8",heap+4096+i,heap+4096+i+n)
  if(status===0) return [0,...[0,1,2,3,6,7,8,17,24,27,29,30].map(i=>s[i])].join(" ")
  if(status===1) return [1,...s.slice(0,4),word(0,s[4]),word(s[4],s[5]).replaceAll("\n","\\n")].join(" ")
  return [status,s[0],s[1]].join(" ")
}
let failures=0
for(const [i,input] of cases.entries()) {
  const actual=run(input)
  if(actual!==expected[i] && ++failures<10) console.error({input,actual,expected:expected[i]})
}
assert.equal(failures,0)
assert.match(run(Buffer.from([0xff])),/^3 /)
assert.match(run('component Foo:\n  view:\n    div\n'),/^4 0 21$/)
assert.match(run('timeline t',1),/^2 /)
assert.match(run('timeline t',2),/^2 /)
assert.match(run('timeline t',3),/^3 /)
console.log(cases.length,"Wasm source projections matched pinned Rust, 5 refusal checks passed")
