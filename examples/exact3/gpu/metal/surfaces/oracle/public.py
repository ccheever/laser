import re, shutil, os, json
from pathlib import Path

def probe(tree,group,work,run,record):
    metal=tree/'metal'
    tests=(metal/'tests/surface.rs').read_text()
    inputs=[(re.search(r'const SURFACE: SurfaceId = SurfaceId\((\d+)\)',tests)[1],
             re.search(r'setup_at\((\d+)\)',tests)[1])]
    for name in ['src/window_tests.rs','tests/pacing.rs']:
        text=(metal/name).read_text()
        inputs.append((re.search(r'const SURFACE: SurfaceId = SurfaceId\((\d+)\)',text)[1],
                       re.search(r'const SIDE: u32 = (\d+)',text)[1]))
    (metal/'examples/inputs').mkdir(exist_ok=True)
    folder=metal/'examples/inputs'
    (folder/'surface_inputs.rs').write_text('const INPUTS:&[(u32,u32)]=&['+','.join('('+a+','+b+')' for a,b in inputs)+'];')
    shutil.copyfile(group/'oracle/public.rs',folder/'main.rs')
    cmd=['cargo','run','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p','exact-gpu-metal','--example','inputs']
    def observed(name):
        lines=run(cmd,name).splitlines()
        return [line for line in lines if line.startswith('gm_')]
    saved=group/'oracle/public.vectors'
    rows=observed('stock-api.log')
    assert rows
    if record: saved.write_text('\n'.join(rows)+'\n')
    assert rows==saved.read_text().splitlines()
    return rows,observed
