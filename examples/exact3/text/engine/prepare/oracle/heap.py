"""Measure transient heap in a separate build of both release drivers."""
import json
import os
from pathlib import Path
from integrate import flags_for
from owners import owners,folder
from run import scratch,run,commands

result={}
for name in ('rust','k'):
    root=scratch/('bench_'+name)
    if name=='k':
        for owner in owners:
            unit='prep_'+owner
            run('clang','-std=c11','-O3','-ffp-contract=off','-include',folder/'heap.h',
                '-c',unit+'/'+unit+'.c','-o',unit+'.o')
            run('ar','rcs','lib'+unit+'_heap.a',unit+'.o')
            path=root/unit/'lib.rs'
            path.write_text(path.read_text().replace(f'name="{unit}"',f'name="{unit}_heap"'))
    src=root/'text/engine/examples/measure.rs'
    code=src.read_text().replace('        ptr\n','        sample_heap();\n        ptr\n')
    code=code.replace('        next\n','        sample_heap();\n        next\n')
    assert code.count('sample_heap();')==2
    code=code.replace('let before = bytes();','let before = bytes(); reset_peak();')
    for var in ('retained','delta','reader_delta'):
        marker=f'let {var} = bytes() - before;'
        assert marker in code
        code=code.replace(marker,marker+f' let {var}_peak=measure_peak(before);')
    code=code.replace('    println!("{corpus}', '''    println!("{:?}", [retained_peak,delta_peak,reader_delta_peak]);
    println!("{corpus}''')
    src.with_name('heap_probe.rs').write_text(code+(folder/'heap.rs').read_text())
    env=dict(os.environ,**(flags_for(True) if name=='k' else {}))
    run('cargo','build','--locked','--offline','--release','-p','exact-text','--example','heap_probe',cwd=root,env=env)
    peak,values=run(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/heap_probe').splitlines()
    checks=list(map(int,values.split()))[3:]
    if name=='rust':
        reference=checks
    else:
        assert checks==reference
        assert json.loads(peak)[0][1]>0
    result[name]=dict(zip(['corpus','switches','readers'],json.loads(peak)))
report=json.loads((folder.parent/'bench.json').read_text())
assert reference[:3]==report['live_bytes'][0][0]
report['heap_probe']=dict(columns=['peak_additional_requested_bytes','owner_arena_peak_requested_bytes'],
                          values=result,commands=commands)
(folder.parent/'bench.json').write_text(json.dumps(report,indent=2)+'\n')
print(result)
