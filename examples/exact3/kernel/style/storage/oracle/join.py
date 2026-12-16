"""Use the lead's assembly and adapters with the storage group installed."""
import hashlib
from limits import raw_adapter
import json
import os
import re
import shutil
import sys
from pathlib import Path
from driver import cargo_bindings, c, start, here
import regressions
import grammar
import writers
import bypass
import answers
from target import select


def build():
    c.stage = c.report['rung1']
    body=c.production(c.prepare(c.work,{},False))
    c.declared(body)
    src=c.work/'style.lsrk'
    src.write_text(body)
    c.stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    c.verify(src,'native64')
    print('joined Lean', c.stage['native64'],flush=True)
    abi=c.abi
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir()
    built=json.loads(c.run(c.laser,'build',src,'--release','--lean','--emit-abi',abi,
                            '--static-lib',abi/'libstyle.a','--json'))
    assert built['ok'] and built['verification_mode']=='lean4'
    if c.standalone:
        c.run(c.laser,'build',src,'--release','--lean','--target=wasm32','-o',c.work/'style.wasm','--json')
        return
    if not c.bench:
        bypass.instrument(abi/'style.rs')
        answers.instrument(abi/'style.rs')
    c.run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',
          abi/'style.rs','-Lnative='+str(abi),'-lstatic=style','--out-dir',abi)
    return cargo_bindings()



def example(name,folder,env):
    return c.cargo(folder,'run','-p','exact-kernel-style','--example',name,env=env)


def compare(folder,env):
    expected=(here/'oracle/vectors.txt').read_text()
    actual=example('storage',folder,env)
    if actual!=expected:
        for i,(a,b) in enumerate(zip(actual.splitlines(),expected.splitlines())):
            if a!=b: raise ValueError((folder,i,a,b))
        raise ValueError('storage count drift')
    counts={}
    for line in actual.splitlines():
        key=line.split()[0]
        counts[key]=counts.get(key,0)+1
    c.stage[folder+'_storage']=dict(counts=counts,sha256=hashlib.sha256(actual.encode()).hexdigest())
    print(folder, counts,flush=True)


def stress(env):
    ex=c.work/'stock/kernel/style/examples'
    shutil.copy('oracle/grammar.rs',ex)
    shutil.copy('environment/oracle/grammar.rs',ex/'environment.inc')
    text=(ex.parent/'src/style/viewport.rs').read_text()
    (ex/'viewport.inc').write_text(text[text.index('pub(super) fn parse'):])
    shutil.copy('oracle/schema_stress.rs',ex)
    raw_adapter(ex/'candidate.inc')
    try:
        log=example('grammar','stock',env)
        count,seed=re.fullmatch(r'compared (\d+) seed (\w+)\s*',log).groups()
        assert int(count)>=1_000_000
        c.stage['generated_inputs']=dict(per_entry=int(count),seed=seed,
            entries=['pixel','viewport','ratio','fallback','safe_area'])
        print(log.strip(),flush=True)
        a,b=map(int,example('schema_stress','stock',env).split())
        assert a and b and a+b>=1_000_000
        c.stage['generated_schemas']=dict(accepted=a,refused=b)
        print('schemas',a,b,flush=True)
    finally:
        for name in ('grammar.rs','schema_stress.rs'):
            (ex/name).unlink()


def checks(env):
    integrated=c.work/'integrated'
    if integrated.exists():
        shutil.rmtree(integrated)
    c.prepare_generator(c.workspace('integrated'))
    c.overlay(integrated,not c.bench)
    writers.install(integrated,True)
    from overlay import bind_resolved
    bind_resolved(integrated)
    if c.bench:
        from timing import bench
        bench(env)
        return
    select(c)
    stock=c.work/'stock'
    if (stock/'kernel/style/examples/storage.rs').exists():
        # A previous standalone invocation had already installed accessors.
        shutil.rmtree(stock)
        c.harvest()
    writers.install(stock)
    c.stage=c.report['rung3']
    compare('stock',None)
    compare('integrated',env)
    assert c.stage['stock_storage']==c.stage['integrated_storage']
    expected=Path('shared/oracle/dispatch.txt').read_bytes()
    c.stage['dispatch']=dict(cases=len(expected.splitlines()),sha256=hashlib.sha256(expected).hexdigest())
    expected=Path('shared/oracle/equivalence.txt').read_bytes()
    assert len(expected.splitlines())==4*20
    for folder,args in [(stock,None),(integrated,env)]:
        path=folder/'kernel/style/examples/storage_children.rs'
        probe=Path('shared/oracle/equivalence.rs').read_text()
        assert probe.count('fn main() {')==1
        path.write_text(probe.replace('fn main() {','fn main() {\n    storage_compare_all();')
                        +(here/'oracle/all_fields.inc').read_text())
        assert example(path.stem,folder.name,args).encode()==expected
    c.stage['typed_children']=dict(cases=80,all_fields=5*256,sha256=hashlib.sha256(expected).hexdigest())
    trace,rows={},{}
    c.stage['stock']=c.stock_suites()
    c.stage['overlay']=c.suites(c.cargo,'integrated',env,trace,rows)
    assert c.stage['stock']==c.stage['overlay']
    assert all(trace['exact-kernel-style'].values()) and any(trace['exact-svg-file'].values())
    c.stage.update(parse_calls=trace,row_calls=rows)
    print(c.stage['overlay'],flush=True)
    c.stage['regressions']=grammar.audit(c.cargo,c.run,c.work,env)
    c.stage['dependent']=regressions.dependent(c.cargo,c.run,c.work,env)
    from collections import Counter
    c.report['setup']['vectors']=Counter(line.split()[0] for line in
        (c.oracle/'vectors.txt').read_text().splitlines())
    c.stage['adapter_replay']=c.adapter_replay(env)
    print('adapter',c.stage['adapter_replay'],flush=True)
    # Collect calls from the installed adapters after all overlays.
    sources=[p for p in (integrated/'kernel').rglob('*') if p.suffix in ('.rs','.inc')]
    sources.extend((c.target/'integrated/release/build').glob('exact-kernel-style*/**/out/*.rs'))
    assert any(p.name=='forwarded.rs' for p in sources)
    required=set(re.findall(r'(?:k|laser_style)::(ks_\w+)\(', '\n'.join(p.read_text() for p in sources)))
    probes=['storage','harvest','errors','mask_cases','copy_cases','diff_cases','relative_cases','generator']
    probes.extend(d.parent.name for d in writers.entries() if d.parent!=here)
    c.stage['skipped_calls']=bypass.audit(c.work,c.target,c.run,c.abi,probes,required)
    c.stage['changed_answers']=answers.audit(c.target,(here/'oracle/vectors.txt').read_bytes())
    c.stage=c.report['rung2']
    stress(env)
    from storage_stress import compare_rows,compare_resolved
    c.stage['storage_rounds']=compare_rows(c,env)
    c.stage['resolved_rounds']=compare_resolved(c,env)
    c.stage=c.report['wasm32']
    src=c.work/'style.lsrk'
    c.verify(src,'wasm32')
    wasm=c.work/'style.wasm'
    c.run(c.laser,'build',src,'--release','--lean','--target=wasm32','-o',wasm,'--json')
    c.stage['bytes']=wasm.stat().st_size


if __name__=='__main__':
    try:
        if c.standalone:
            c.work.mkdir(exist_ok=True,parents=True)
        else:
            start()
        env=build()
        if not c.standalone:
            checks(env)
    except Exception as error:
        c.report['failures'].append(str(error))
        raise
    finally:
        if not c.standalone:
            dest=c.work/'baseline.json' if c.bench else c.work/'combined.json'
            dest.write_text(json.dumps(c.report,indent=2)+'\n')
