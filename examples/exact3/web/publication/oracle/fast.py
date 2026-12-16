"""Run just this unit's fixed vectors, stopping at the first false result."""
import os, re, subprocess

def run(src, code):
    tests=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(\) -> bool:',code)
    assert tests
    code+='\n@export_abi\npub fn web_publication_sweep() -> u32:\n\tfacets fuel\n'
    for i,name in enumerate(tests,1):
        code+=f'\tif not {name}(): return {i}\n'
    src.write_text(code+'\treturn 0\n')
    dst=src.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'],'build',src,'--dev','--lean','--target=wasm32','-o',dst],check=True)
    subprocess.run(['node','-e',"""
const m=new WebAssembly.Module(require('node:fs').readFileSync(process.argv[1]))
const k=new WebAssembly.Instance(m).exports
const ptr=k.memory.grow(1)*65536
const status=k.laser_web_publication_sweep(ptr)
const failed=new DataView(k.memory.buffer).getUint32(ptr,true)
if (status!==0 || failed!==0) throw Error('status '+status+' test '+failed)
""",dst],check=True,timeout=30)
