"""Exercise every frozen field across a real K module boundary in both directions."""
import hashlib
import json
import re
import shutil
from pathlib import Path
from check import OUT, LASER, build, run

def declarations(work):
    work.mkdir(exist_ok=True)
    src=Path('shared.lsrk')
    # Keep record identities intact. In particular, do not flatten the
    # declarations of the six shared operations into the frozen module.
    files=[src,*sorted(Path('shared').glob('*.lsrk')),
           Path('generator/vendor/base/table.lsrk'),Path('engine/engine.lsrk')]
    rows=[]
    imports=[]
    owners={}
    for path in files:
        shutil.copyfile(path,work/path.name)
        text=path.read_text()
        found=re.findall(r'^pub record (\w+):\n((?:\t.+\n)+)',text,re.M)
        assert len(found)==len(re.findall(r'^pub record ',text,re.M)),path
        if not found: continue
        if path==src: assert len(found)==28
        for name,_ in found:
            assert name not in owners,name
            owners[name]=str(path)
        imports.append('from "'+path.name+'" import '+', '.join(name for name,_ in found))
        rows.extend(found)
    fields={name:re.findall(r'^\t(\w+): (\w+)$',body,re.M) for name,body in rows}
    return rows,imports,owners,fields


def probe():
    work=OUT/'schema'
    src=Path('shared.lsrk')
    rows,imports,owners,fields=declarations(work)
    names=list(owners)
    helper=list(imports)
    app=[*imports,'from "roundtrip.lsrk" import '+', '.join('lc_pass_'+n for n in names),
         '@export_abi','pub fn lc_probe() -> u32:', '\tfacets no_gc']
    count=0
    for name,body in rows:
        assert len(fields[name])==len(body.splitlines())
        params=[]
        for field,ty in fields[name]:
            count+=1
            params.append(f'{field}: {count}')
        helper.extend([f'pub fn lc_pass_{name}(row: {name}) -> {name}:','\treturn row',''])
        app.append(f'\tlet v{count}=lc_pass_{name}({name}('+', '.join(params)+'))')
        for j,(field,_) in enumerate(fields[name],count-len(params)+1):
            app.append(f'\tif v{count}.{field}!={j}: return {j}')
    app.append('\treturn 0')
    (work/'roundtrip.lsrk').write_text('\n'.join(helper))
    p=work/'schema.lsrk'
    p.write_text('\n'.join(app)+'\n')
    native=build(p,'--static-lib',work/'libschema.a')
    wasm=build(p,'--target=wasm32','-o',work/'schema.wasm')
    (work/'main.c').write_text('#include <stdint.h>\nextern uint32_t laser_lc_probe(uint32_t *);\nint main(void){uint32_t v=1;return laser_lc_probe(&v)||v;}\n')
    run('clang',work/'main.c',work/'libschema.a','-o',work/'probe')
    run(work/'probe')
    run('node','-e',"""const a=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync(process.argv[1]))).exports;
const p=a.memory.grow(1)*65536; const d=new DataView(a.memory.buffer); d.setUint32(p,1,true);
if(a.laser_lc_probe(p)||d.getUint32(p,true))throw Error("record mismatch")""",work/'schema.wasm')
    return dict(records=names,owners=owners,fields=count,native=native,wasm32=wasm,
                shared_sha256=hashlib.sha256(src.read_bytes()).hexdigest())

if __name__=='__main__':
    print(json.dumps(probe()))
