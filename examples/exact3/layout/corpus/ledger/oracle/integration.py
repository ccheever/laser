"""Compare unmodified Cargo test bodies using a private workspace."""
import json, os, sys
from pathlib import Path
from check import OUT, RUST, SRC, run, COMMANDS
from workspace import tree, put, ARGS
from overlay import install
from connected import build, producers, trace
import re

def execute(package,adapter):
    root=RUST
    mode='adapter' if adapter else 'stock'
    env={}
    if adapter:
        trace()
        root=tree('ledger_integration')
        src=root/'layout/corpus/src'
        put(src/'main.rs',(SRC/'main.rs').read_bytes()+b"""
#[link(name="connected",kind="static")] extern "C" {}
#[allow(dead_code,unused_imports)] mod lc {include!(concat!(env!("LC_LIB"),"/observed.rs"));}
""")
        install(src,SRC)
        producers(src)
        put(src/'box_page.rs',Path('oracle/adapter/box_page.rs').read_bytes())
        parity='layout/parity/tests/parity.rs'
        put(root/parity,(RUST/parity).read_bytes()+b"""
#[link(name="connected",kind="static")] extern "C" {}
#[allow(dead_code,unused_imports)] mod lc {include!(concat!(env!("LC_LIB"),"/observed.rs"));}
""")
        env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'}
    target=OUT/(mode+'-target')
    code,log=run(*ARGS,'--target-dir',target,'-p','exact-layout-'+package,'--','--test-threads=2','--show-output',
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
    visited=sorted(set(re.findall(r'^ledger-gate (lc_\w+)$',log.decode(errors='replace'),re.M)))
    if adapter:
        assert 'lc_box_page_page' in visited,visited
        if package=='corpus':
            assert {'lc_ledger_members','lc_representatives_next','lc_representatives_seed','lc_representatives_frames','lc_reduce_target','lc_ledger_notice','lc_ledger_observe','lc_shape_key','lc_ledger_accept','lc_ledger_verify','lc_ledger_finish','lc_representatives_parse','lc_reduce_candidate'}<=set(visited),visited
    return dict(visited=visited,diagnostic=diagnostic.group().decode().splitlines() if diagnostic else [],**totals,exit=code,failures=failures,group=sorted(cases))

def process_checks():
    def command(mode,argv,replace=''):
        exe=OUT/(mode+'-target')/'release/exact-layout-corpus'
        code,log=run(exe,*argv,cwd=OUT,env={'LC_LEDGER_REPLACE':replace},failure=None)
        return code,re.sub(rb'^ledger-gate lc_\w+\n',b'',log,flags=re.M)
    inputs=[[],['unknown'],['capture','no-such-family'],['case','bad'],['cluster','a','b']]
    for args in inputs:
        expected=command('stock',args)
        assert expected==command('adapter',args) and expected[0]==1
    code,msg=command('stock',[])
    assert command('adapter',[],'lc_main_run')==(code,b'!'+msg[1:])
    assert command('adapter',[],'lc_run')==(0,b'')
    assert command('adapter',[],'lc_main_status')==(77,msg)
    log=(OUT/'adapter-corpus.log').read_text()
    path=re.search(r'Running unittests src/main.rs \((.*)\)',log)[1]
    test='reduce::tests::cluster_keys_keep_declaration_values_and_the_delta'
    cwd=OUT/'ledger_integration/layout/corpus'
    good=run(path,'--exact',test,cwd=cwd)
    bad=run(path,'--exact',test,cwd=cwd,env={'LC_LEDGER_REPLACE':'lc_shape_key'},failure=True)
    assert b'1 passed' in good and b'1 failed' in bad and b'block[width:1%]' in bad
    return dict(argv=inputs,replacements_refused=['lc_main_run','lc_run','lc_main_status','lc_shape_key'])

if __name__=='__main__':
    packages=['corpus','parity']
    linked={} if "stock" in sys.argv else build()
    if 'adapter' in sys.argv:
        for p in packages: execute(p,True)
        sys.exit(0)
    results={p:{'stock':execute(p,False)} for p in packages}
    if 'stock' in sys.argv: sys.exit(0)
    for p in packages:
        results[p]['adapter']=execute(p,True)
        stock,actual=results[p].values()
        assert all(stock[k]==actual[k] for k in stock if k!='visited'),(stock,actual)
    assert len(results['corpus']['adapter']['group'])==16
    file=Path('ledger/evidence.json')
    report=json.loads(file.read_text())
    report.update(integration=results,connected=linked,process=process_checks(),rung3_passed=False)
    report['commands'].extend(COMMANDS)
    file.write_text(json.dumps(report,indent=2)+'\n')
