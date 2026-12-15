const fs=require('node:fs')
const e=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('wb.wasm'))).exports
const p=e.__heap_base.value
e.memory.grow(1)
for (const [i, name] of ['VALUE','MEMORY'].entries()) {
    if(e.laser_wb_limit(i,p)) throw Error('limit export trapped')
    console.log('pub const MAX_'+name+'_BYTES:usize='+new DataView(e.memory.buffer).getBigUint64(p,true)+';')
}
