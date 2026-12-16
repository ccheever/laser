const fs = require("node:fs")
const assert = require("node:assert/strict")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const names = WebAssembly.Module.exports(mod).map(x=>x.name)
const surface = names.filter(n=>n.startsWith("webdevice_") || n.startsWith("fixture"))
for (const name of ["make","attach","resize","detach","recover","submit","adapter","poll","lost","generation","pending","uploaded"]) {
  if (!surface.includes("webdevice_"+name)) throw Error(name)
}
// These two debug exports have no JS effects. Reject any attempted host call.
const imports = {}
for (const {module,name,kind} of WebAssembly.Module.imports(mod)) {
  assert.equal(kind,"function")
  const group = imports[module] ??= {}
  group[name] = () => {throw Error(name)}
}
const w = new WebAssembly.Instance(mod,imports).exports
const recorded = fs.readFileSync("oracle/requests.lsrk","utf8")
function check(index,fn,...args) {
  const test = recorded.split("pub fn test_submit_"+index+"()")[1]
  const hex = test.match(/src: b"([^"]+)"/)[1].replaceAll("\\x","")
  const expected = Buffer.from(hex,"hex")
  const result = w.__wbindgen_malloc(8,4)
  fn(result,...args)
  const [p,n] = new Uint32Array(w.memory.buffer,result,2)
  assert.deepEqual(Buffer.from(w.memory.buffer,p,n),expected)
  w.__wbindgen_free(p,n,1)
  w.__wbindgen_free(result,8,4)
}
check(0,w.fixtureSurface,11,13,23,2)
let g = 17
for (let i=0;i<2;i++) g = (Math.imul(g,1664525)+1013904223)>>>0
check(1,w.fixture,g,3,g%64)
console.log(JSON.stringify({surface,recordings:2}))
