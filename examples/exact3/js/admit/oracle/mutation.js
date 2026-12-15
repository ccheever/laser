// Compare both raw ABI refusals and harvested calls before the broader
// differential in wasm.js. Exit 7 is reserved for semantic mismatches.
const fs = require('node:fs')
const vectors = fs.readFileSync('vectors.bin')
const groups = JSON.parse(fs.readFileSync('groups.json'))
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = e.__heap_base.value
e.memory.grow(64)
const mem = Buffer.from(e.memory.buffer)
function slice(offset, ptr, len) {
  mem.writeUInt32LE(ptr, base + offset)
  mem.writeUInt32LE(len, base + offset + 4)
  return base + offset
}
const entries = [e.laser_ja_admit_source, e.laser_ja_admit_and_rewrite_traps]
function check(run, bytes, o, g, words, cooked, capacity, expected, answer, label) {
  const src = base + 48
  const t = (src + bytes.length + 3) & ~3
  const buf = t + words * 4
  const dst = buf + cooked
  bytes.copy(mem, src)
  const status = run(slice(0,src,bytes.length),o,g,slice(8,t,words),slice(16,buf,cooked),
                     slice(24,dst,capacity),base+32)
  const len = mem.readUInt32LE(base+32)
  if (status || len!==expected || (answer && !mem.subarray(dst,dst+len).equals(answer))) {
    console.log('mismatch',label,'status',status,'length',len,'expected',expected)
    throw new Mismatch()
  }
}
class Mismatch extends Error {}
function main() {
  let raw = 0
  for (const run of entries) {
    const call = (bytes,o,g,t,b,d,n) => check(run,Buffer.from(bytes),o,g,t,b,d,n,null,'ABI '+raw++)
    call(' ',0,0,54,1,30,run===entries[0] ? 28 : 29)
    for (const bytes of [[0xf5,128,128,144],[0xf6,128,128,128],[0xf7,128,128,128],[0xc2,6],
        [0x80],[0xc1,191],[0xe0,159,191],[0xed,160,128],[0xf0,143,191,191],[0xf4,144,128,128],
        [0xc2],[0xe0,160],[0xf0,144,128],[0xe2,128,0],[0xf1,144,128,192]]) {
      call(bytes,0,0,0,0,0,2)
    }
    for (const [o,g] of [[0,8],[1,0xffffffff],[2,0]]) call('window',o,g,144,6,200,1)
    call([0xc2,6],0,8,0,0,0,1)
    call([0xc2,6],2,0,0,0,0,1)
    call('window',0,0,144,5,0,3)
    call('',0,0,35,0,28,3)
    if (run===entries[0]) call('!'.repeat(8192),0,0,8196*9,8192,28,28)
    for (const extra of [1,2,3,4,5]) call('!'.repeat(8192+extra),0,0,8196*9,8200,28,3)
    for (const n of [8192,8193,8194,8195,8196]) call('!'.repeat(n)+'\x60\x60',0,0,8196*9,8200,28,3)
    call('window',0,0,144,5,200,3)
    call('window',0,0,143,6,200,3)
    for (let d=0; d<=28; d++) {
      call('window',0,0,144,6,d,4)
      call('',1,7,36,0,d,d===28 ? 28 : 4)
    }
  }
  let count = 0
  for (let pos = 0; pos < vectors.length;) {
    const o = vectors[pos], g = vectors[pos+1], w = vectors[pos+2]
    const n = vectors.readUInt32LE(pos+3), size = vectors.readUInt32LE(pos+7)
    pos += 11
    check(entries[w],vectors.subarray(pos,pos+n),o,g,n*18+36,n,4096,size,
          vectors.subarray(pos+n,pos+n+size),'vector '+count++)
    // A short destination must withhold publication. The continuation must
    // then produce the same answer with the first prefix still in place.
    const src = base+48, t = (src+n+3)&~3, buf = t+4*(n*18+36), dst = buf+n
    const state = base+3600000
    mem.fill(0,state,state+96)
    mem.fill(0xcd,dst,dst+size)
    for (const cap of [size-1,size]) {
      const status = e.laser_ja_resume(slice(0,src,n),o,g,w,slice(8,t,n*18+36),
        slice(16,buf,n),slice(24,dst,cap),slice(40,state,24),base+32)
      const len = mem.readUInt32LE(base+32)
      const rewritten = w && vectors.readUInt32LE(pos+n+20)
      const replacements = rewritten ? vectors.readUInt32LE(pos+n+4) : 0
      if (status || (cap===size && mem.readUInt32LE(state+20)!==replacements) || len!==(cap<size ? 4 : size) ||
          (cap===size && !mem.subarray(dst,dst+size).equals(vectors.subarray(pos+n,pos+n+size)))) {
        console.log('mismatch resume',count-1,cap,status,len)
        throw new Mismatch()
      }
      raw++
    }
    pos += n+size
  }
  if (count!==Object.values(groups).reduce((a,b)=>a+b,0)) throw Error('unexpected packet count')
  console.log(count,'vectors and',raw,'ABI checks matched')
  }
  try { main() } catch (error) {
    if (!(error instanceof Mismatch)) throw error
    process.exitCode = 7
}
