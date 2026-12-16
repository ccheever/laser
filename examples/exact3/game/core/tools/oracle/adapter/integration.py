"""Run stock test inputs and check that each forwarded entry is necessary."""
import json
import os
from pathlib import Path
import re
import subprocess as sp
import sys

here=Path(__file__).resolve().parent
reference=Path(os.environ['RUST_TREE'])
cases=['tools::a_watch_shows_a_restore','tools::a_watch_records_the_tick',
       'tools::a_large_resource_written','tools::input_alone','tools::rows_marked_alone',
       'tools::the_order_test_finds_a_message','content_difference::computed_content',
       'present_fixes::repeated_outside','capability_and_allocator']


def invoke(args,env,cwd=None):
    p=sp.run(args,env=env,cwd=cwd,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout


def probe(adapted):
    env=os.environ.copy()
    if adapted:
        root=Path.cwd()/'integration'
        env.update(CARGO_TARGET_DIR=str(Path.cwd()/'adapter-target'),RUSTFLAGS=f'-Lnative={Path.cwd()}',
                   TOOLS_ABI=str(Path.cwd()/'bridge.rs'))
    else:
        root=reference
    binary='adapter_probe' if adapted else 'stock_probe'
    cargo=['cargo','build','--offline','--locked','--message-format=json','-p','exact-game-core','-p','exact-game-drift']
    log=invoke(cargo,env,root/'game')
    dirs=set()
    libs=[]
    for line in log.splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        for f in msg.get('filenames',[]):
            dirs.add(Path(f).parent)
            name=msg['target']['name']
            if f.endswith('.rlib') and name in ('exact_game_core','exact_game_drift'):
                libs.extend(['--extern',f'{name}={f}'])
    assert len(libs)==4
    src=reference/'game/core/tests'
    mod=''.join(f'#[path=r"{src}/{p}.rs"] mod {p.split("/")[0]};\n' for p in ['games/mod','tools','content_difference','present_fixes'])
    Path('probe.rs').write_text(mod+(here/'probe.rs').read_text())
    env['CARGO_PKG_NAME']='exact-game-core'
    rustc=['rustc','--edition=2021','-Adead_code','-O','-Cdebug-assertions=yes','-Coverflow-checks=yes',
           '--test','probe.rs','-o',binary,'-Lnative=.',*libs,*[f'-Ldependency={d}' for d in sorted(dirs)]]
    invoke(rustc,env)
    answer=invoke(['./'+binary,'--test-threads=1','tools::','content_difference::','capability_and_allocator'],env)
    names=sorted(re.findall(r'^test (\S+) \.\.\. ok$',answer,re.M))
    for module in ('tools','content_difference'):
        expected=(src/(module+'.rs')).read_text().count('#[test]')
        assert sum(name.startswith(module+'::') for name in names)==expected
    Path(binary+'.log').write_text(answer)
    print(binary,len(names),'passed',flush=True)
    return names


def exercised(names):
    evidence={}
    for name in names:
        if name=='capability_and_allocator': continue
        run=['./adapter_probe','--test-threads=1','--nocapture','--exact',name]
        with Path('trace.log').open('w+') as f:
            sp.run(run,env=dict(os.environ,GC_TOOLS_SKIP='trace'),stdout=f,stderr=sp.STDOUT,check=True)
            f.seek(0)
            hits=sorted({m[1] for line in f if (m:=re.search(r'entered (gc_\w+)',line))})
        assert hits,name
        evidence[name]=hits
    print(len(evidence),'assigned tests called K',flush=True)
    return evidence


def bypass():
    names=Path('entries').read_text().splitlines()
    required=(here/'required.txt').read_text().splitlines()
    # Discovering calls from the adapter alone would also shrink the
    # expected set when an entire K call is replaced with Rust.
    assert names==required,(set(required)-set(names),set(names)-set(required))
    run=['./adapter_probe','--test-threads=1','--nocapture']
    calls={}
    fallback={}
    for case in cases:
        trace=invoke([*run,case],dict(os.environ,GC_TOOLS_SKIP='trace'))
        assert '1 passed' in trace,case
        # The same case passes with all answers supplied by stock Rust.
        # Apply the positive entry requirement to this correct substitution
        # as well as to the individual pre-call refusals below.
        control=invoke(['./stock_probe',*run[1:],case],dict(os.environ,GC_TOOLS_SKIP='trace'))
        assert '1 passed' in control,case
        fallback[case]=set(re.findall(r'entered (gc_\w+)',control))
        for name in re.findall(r'entered (gc_\w+)',trace):
            calls.setdefault(name,case)
    assert set(names)==set(calls),(set(names)-set(calls),set(calls)-set(names))
    for name in names:
        assert name not in fallback[calls[name]],name
        bad=sp.run([*run,calls[name]],env=dict(os.environ,GC_TOOLS_SKIP=name),text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
        assert bad.returncode and 'omitted '+name in bad.stdout and '1 failed' in bad.stdout,(name,bad.stdout[-800:])
    return calls


if __name__=='__main__':
    stock=probe(False)
    assert stock==probe(True)
    samples=int(os.environ.get("TOOLS_SAMPLES",256))
    def reports(binary):
        lines=invoke([binary,'--test-threads=1','--nocapture','--exact','live_reports'],os.environ).splitlines()
        rows=[s[s.index('LIVE '):] for s in lines if 'LIVE ' in s]
        assert len(rows)==samples and samples>0
        return rows
    baseline=reports('./stock_probe')
    adapted=reports('./adapter_probe')
    for x,y in zip(baseline,adapted):
        assert x==y,(x,y)
    print(samples,'generated live reports matched',flush=True)
    def presentation(binary):
        lines=invoke([binary,'--test-threads=1','--nocapture','--exact','presentation_site'],os.environ).splitlines()
        site,=[s[s.index('SITE '):] for s in lines if 'SITE ' in s]
        return site
    site=presentation('./stock_probe')
    assert site==presentation('./adapter_probe'),(site,presentation('./adapter_probe'))
    print(site,flush=True)
    refused=bypass()
    hits=exercised(stock)
    Path('controls.json').write_text(json.dumps(dict(site=site,live=len(baseline),inputs=stock,omissions=refused,hits=hits)))
    print('Omission and stock replacement controls refused',len(refused))
