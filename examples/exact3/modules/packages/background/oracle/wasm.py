import json, os, re, shutil, subprocess
from pathlib import Path

def replay_wasm(tmp,rows,wire,pack,laser,run,profile='--release'):
    # Ubuntu clang asks for wasm-ld-MAJOR. The bundled rust-lld selects
    # its wasm driver from argv[0].
    version=subprocess.check_output(['clang','--version'],text=True)
    major=re.search(r'version (\d+)',version)[1]
    rustlib=Path(subprocess.check_output(['rustc','--print','target-libdir'],text=True).strip())
    linker=rustlib.parent/'bin/rust-lld'
    if linker.exists():
        for name in ('wasm-ld','wasm-ld-'+major):
            if not shutil.which(name):
                path=tmp/name
                path.unlink(missing_ok=True)
                path.symlink_to(linker)
        os.environ['PATH']=str(tmp)+os.pathsep+os.environ['PATH']
    run('wasm',[laser,'build','background.lsrk','--target=wasm32',profile,'--lean','-o','bg.wasm'])
    cases=[]
    for kind,*parts in rows:
        value=parts.pop()
        if kind=='host':
            events=[]
            for cmd,answer,*effects in value:
                steps=effects[0] if effects else [[None,None]]
                events.append([wire(cmd),wire(answer) if answer is not None else '',[[tag,wire(c),*map(wire,r)] for tag,c,*r in steps]])
            cases.append([kind,events])
        elif kind=='redirect':
            grants,urls=parts
            cases.append([kind,b''.join(pack(x) for row in grants for x in row).hex(),
                          b''.join(pack(x) for x in urls).hex(),str((value[1]<<32)|value[0])])
        elif kind=='validate':
            cases.append([kind,parts[0],str(parts[1]),value])
        elif kind=='schema':
            cases.append([kind,value])
        else:
            cases.append([kind,*map(wire,parts),wire(value)])
    (tmp/'wasm.json').write_text(json.dumps(cases))
    shutil.copyfile('oracle/wasm.js',tmp/'wasm.js')
    run('node',['node','wasm.js'])
