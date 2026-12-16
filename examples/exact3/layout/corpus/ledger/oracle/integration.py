"""Compare unmodified Cargo test bodies using a private workspace."""
import json, os, sys
from pathlib import Path
from check import OUT, RUST, SRC, run, COMMANDS
from workspace import tree, put, ARGS
from overlay import install
import re

def execute(package,adapter):
    root=RUST
    mode='adapter' if adapter else 'stock'
    env={}
    if adapter:
        root=tree('ledger_integration')
        src=root/'layout/corpus/src'
        put(src/'main.rs',(SRC/'main.rs').read_bytes()+b"""
#[link(name="ledger",kind="static")] extern "C" {}
#[allow(dead_code,unused_imports)] mod lc {include!(concat!(env!("LC_LIB"),"/ledger.rs"));}
""")
        install(src,SRC)
        put(src/'box_page.rs',Path('oracle/adapter/box_page.rs').read_bytes())
        parity='layout/parity/tests/parity.rs'
        put(root/parity,(RUST/parity).read_bytes()+b"""
#[link(name="ledger",kind="static")] extern "C" {}
#[allow(dead_code,unused_imports)] mod lc {include!(concat!(env!("LC_LIB"),"/ledger.rs"));}
""")
        env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'}
    target=OUT/(mode+'-target')
    code,log=run(*ARGS,'--target-dir',target,'-p','exact-layout-'+package,'--','--test-threads=2',
                 cwd=root,env=env,failure=None)
    (OUT/(mode+'-'+package+'.log')).write_bytes(log)
    results=re.findall(rb'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    if len(results)!={'corpus':3,'parity':2}[package]:
        raise RuntimeError(log.decode(errors='replace')[-3500:])
    totals={k:sum(map(int,col)) for k,col in zip(['passed','failed','ignored'],zip(*results))}
    failures=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',log.decode(errors='replace'),re.M))
    assert len(failures)==totals['failed'] and bool(code)==bool(failures)
    cases=re.findall(r'^test ((?:ledger|reduce|representatives)::\S+) \.\.\. ok$',log.decode(errors='replace'),re.M)
    print(mode,package,totals,failures,flush=True)
    diagnostic=re.search(rb'controls-paragraph-line-edges-differing.tsv is not .*?kept and gone: \d+ rows',log,re.S)
    return dict(diagnostic=diagnostic.group().decode().splitlines() if diagnostic else [],**totals,exit=code,failures=failures,group=sorted(cases))

if __name__=='__main__':
    packages=['corpus','parity']
    if 'adapter' in sys.argv:
        for p in packages: execute(p,True)
        sys.exit(0)
    results={p:{'stock':execute(p,False)} for p in packages}
    if 'stock' in sys.argv: sys.exit(0)
    for p in packages:
        results[p]['adapter']=execute(p,True)
        assert results[p]['stock']==results[p]['adapter']
    assert len(results['corpus']['adapter']['group'])==16
    file=Path('ledger/evidence.json')
    report=json.loads(file.read_text())
    report.update(integration=results)
    report['commands'].extend(COMMANDS)
    file.write_text(json.dumps(report,indent=2)+'\n')
