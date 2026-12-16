"""Shared driver for independently runnable corpus groups. All paths are relative."""
import hashlib
import json
import lzma
import os
import platform
import resource
import sys
from pathlib import Path

from check import COMMANDS, LASER, OUT, SRC, join, native, raw, run, test, wasm, words
from harness import compile_oracle


def production(group):
    paths=Path(group,'join.txt').read_text().splitlines()
    return join([Path(group,f) for f in paths if f and not f.startswith('#')])


def verify(lib, modules, suite, faults, extra=None, imports='', support='', wasm_stack=None):
    folder=Path(lib)
    oracle=folder/'oracle'
    mode=sys.argv[1:] or ['full']
    code=imports+production(lib)
    cases=oracle/'cases.jsonl.xz'
    data=lzma.decompress(cases.read_bytes())
    tests=suite(list(map(json.loads,data.splitlines())))
    n=tests.count('pub fn test_lc_')
    assert n>0
    if mode==['replay']:
        resource.setrlimit(resource.RLIMIT_CPU,(40,41))
        if 'LC_SAMPLE_MODULE' in os.environ:
            from focused import select
            tests=select(folder/(os.environ['LC_SAMPLE_MODULE']+'.lsrk'),code,tests)
            n=tests.count('pub fn test_lc_')
        print(test(code+'\n'+tests,n))
        return
    if mode==['full']:
        exe=compile_oracle(lib+'_vectors',support+(oracle/'vectors.rs').read_text(),modules)
        fresh=run(exe)
        if fresh!=data:
            (OUT/'new.jsonl').write_bytes(fresh)
            raise RuntimeError('changed oracle observations, see new.jsonl')
    source=OUT/(lib+'.lsrk')
    source.write_text(code)
    report={'compiler_pin':os.environ['K_PIN'],'exact3_pin':os.environ['EXACT3_PIN'],
            'host':platform.platform(),'rustc':run('rustc','--version').decode().strip(),
            'compiler_sha256':hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
            'source_sha256':hashlib.sha256(code.encode()).hexdigest(),
            'records':len(data.splitlines()),'commands':COMMANDS,'rung':2}
    report['replay']=test(code+'\n'+tests,n)
    report['native']=native(source)
    script=OUT/'wasmcheck.lsrk'
    script.write_text(code+'\n'+tests.replace('pub fn test_lc_','@export_abi\npub fn test_lc_'))
    report['wasm32']=wasm(script, wasm_stack)
    report['wasm_tests']=int(run('node','oracle/wasm.js',script.with_suffix('.wasm')))
    assert report['wasm_tests']==n
    if mode==['audit']:
        return
    from seeded import previous
    cached=previous(lib,script.read_text(),faults)
    if extra: report['differential']=extra()
    if cached:
        # Preserve the transcript of the original fault invocations after
        # verifying the other stages against fresh observations.
        for key,value in report.items():
            if key!='commands':
                assert cached[key]==value,(lib,key)
        if mode==['full'] and 'offline' in cached:
            # A second process records its own Cargo, compiler and executable
            # invocations. Remove its earlier suffix before it appends again.
            commands=cached['commands']
            assert commands[-1]=='$TMPDIR/'+lib+'_offline'
            assert commands[-2].startswith('rustc $TMPDIR/'+lib+'_offline-src/')
            assert commands[-3].startswith('cargo test ')
            cached['commands']=commands[:-3]
            del cached['offline']
            (folder/'evidence.json').write_text(json.dumps(cached,indent=2)+'\n')
        print(lib,report['replay'],flush=True)
        return
    refused={}
    for name,(old,new) in faults.items():
        assert old in code and old!=new,old
        result=test(code.replace(old,new,1)+'\n'+tests,n,bad=True)
        refused[name]={'was':old,'became':new,'failed':result['failed']}
    report['mutations']=refused
    (folder/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(lib,report['replay'],len(refused),'faults refused',flush=True)
