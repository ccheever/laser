import json, os, platform, random, re, statistics, subprocess, sys
from stage import root, work, stage
from replay import replay

laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'

def run(*args):
    print('>',*args,flush=True)
    return subprocess.check_output(args,cwd=work,text=True)

def bench():
    adapter=(root/'oracle/adapter/bridge.rs').read_text()
    (work/'adapter_fn.rs').write_text(adapter[adapter.index('pub(crate) fn retained'):adapter.index('include!("table.rs")')])
    (work/'bench.rs').write_bytes((root/'oracle/bench.rs').read_bytes())
    run('rustc','--edition=2021','-O','--extern','design=libdesign.rlib','bench.rs','-o','bench')
    p=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    pairs=list(map(json.loads,p.stdout.read().splitlines()))
    rng=random.Random(324)
    def estimate(i,j):
        change=[100*(a[i]/a[j]-1) for a in pairs]
        samples=sorted(statistics.median(rng.choices(change,k=len(change))) for _ in range(4000))
        return [round(v,2) for v in (statistics.median(change),samples[100],samples[3899])]
    report=dict(workload='50000 alternating retained regions, reverse order on odd samples',
                columns=['Rust borrowed','K borrowed','Rust shipping','K adapter','Rust control'],ns=pairs,
                combined_peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),
                percent_median_bootstrap95=dict(k_vs_borrowed=estimate(1,0),adapter_vs_shipping=estimate(3,2),noise=estimate(4,0)))
    print(json.dumps(report,indent=2))
    (root/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')

def build():
    stage()
    log=run(laser,'verify','design.lsrk','--lean')
    (work/'verify.log').write_text(log)
    approved,total=map(int,re.search(r'LEAN CHECKED .*?(\d+)/(\d+) sites',log).groups())
    out=run(laser,'build','design.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdesign.a')
    print(out)
    run('rustc','--edition=2021','--crate-name','design','--crate-type=rlib','-O','abi/design.rs','-L','.','-l','static=design','-o','libdesign.rlib')
    pin=re.search(r'laserc \(git ([0-9a-f]+)\)',(work/'abi/design.rs').read_text())[1]
    assert os.environ['K_PIN'].startswith(pin),pin
    return dict(binding_git=pin,command='laser verify design.lsrk --lean',approved=approved,residual=total-approved,
                release='laser build design.lsrk --release --lean --emit-abi abi --static-lib libdesign.a')

def local():
    subprocess.run(['python3','-B','../../base/refresh.py','vendor/base'],cwd=root,check=True)
    from stage import shared_json
    shared=shared_json()[0].parent
    subprocess.run(['python3','-B','../../base/refresh.py',shared],cwd=root,check=True)
    result=build()
    from storage import build as native_owner
    result['owner']=native_owner()
    import imports
    result['import_owner']=imports.build()
    import styles
    result['style_owner']=styles.build()
    if mode=='build': return
    from harvest import harvest
    counts={}
    for name,data in harvest():
        assert data and data==(root/f'oracle/{name}.tsv').read_bytes(),name
        counts[name]=len(data.splitlines())
    if mode=='bench':
        import value_probe
        bench()
        return value_probe.bench()
    if mode=='routes':
        from route_bench import measure
        return measure()
    from boundary import measure as measure_map
    comparisons=imports.probe()
    if mode=='maps': measure_map('imports')
    style_checks=styles.probe()
    if mode=='maps': return measure_map('styles')
    import error_probe
    errors,error_checks=error_probe.harvest()
    assert errors==(root/'oracle/errors.lsrk').read_text()
    import positions, faults, controls, value_probe, capacity
    values=value_probe.check()
    position_checks=positions.run()
    substitutions=controls.controls()
    audit_faults=faults.run()
    sweep=int(run('./vectors','sweep'))
    scripts=int(run('./vectors','scripts'))
    assert min(sweep,scripts)>=1000000
    evidence=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
                  rustc=run('rustc','--version').strip(),host=platform.platform(),
                  rung1=result,capacity=capacity.check(),json_values=values,substitutions=substitutions,audit_faults=audit_faults,positions=position_checks,imports=comparisons,styles=style_checks,errors=error_checks,replay=replay(),wasm=replay(True),
                  vectors=counts,script_sweep=dict(command='./vectors scripts',passed=scripts),
                  sweep=dict(command='./vectors sweep',passed=sweep))
    (work/'local.json').write_text(json.dumps(evidence,indent=2)+'\n')
    return evidence

def audit():
    import mutate
    os.environ['CARGO_TARGET_DIR']=str(work/'mutant')
    mutate.sample(mutate.files())

def finish():
    import mutate, suites
    evidence=json.loads((work/'local.json').read_text())
    samples=mutate.results()
    for name,row in samples.items():
        stem=name.removesuffix('.lsrk')
        assert row['pin']==evidence['compiler'] and row['tried']==40,name
        if stem in mutate.earlier:
            row['fast']=True
            row['first']='python3 -B oracle/focused.py '+stem
        elif row['fast']:
            guard='python3 -B oracle/index_limit.py && ' if stem=='scripts' else ''
            row['first']=guard+'python3 -B oracle/fast.py '+stem
        row['run']=('python3 -B oracle/capacity.py && ' if stem=='storage' else '')+'./check.sh replay'
    evidence['mutations']=dict(command='./check.sh audit',max_faults=40,worker_limit=2,
                                manifest='oracle/mutations/inputs.json',
                                files=samples,equivalence='mutation-survivors.tsv',
                                storage_guard='python3 -B oracle/capacity.py',driver='oracle/mutate.py')
    evidence['integration']=suites.collect()
    evidence['group_build']=json.loads((work/'joined.json').read_text())
    evidence['integration']['build']='python3 -B oracle/join_edits.py'
    from forma import assembly
    import hashlib
    evidence['integration']['forma_assembly_sha256']=hashlib.sha256(assembly().encode()).hexdigest()
    for variant,log in [('web','broad.log'),('web_forma','next/editdep.log')]:
        approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',(work/log).read_text()).groups())
        evidence['integration'][variant]=dict(approved=approved,residual=total-approved)
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    suites.require_match(evidence['integration'])
    if any(r['tried']!=r['refused']+r['equivalent'] for r in evidence['mutations']['files'].values()):
        raise SystemExit('Mutation sample has unclassified outcomes')

if __name__=='__main__':
    if mode=='replay':
        replay()
    elif mode in ['local','build','bench','routes','maps']:
        local()
    elif mode=='joined':
        from group import joined
        joined()
    elif mode=='audit':
        audit()
    elif mode=='report':
        finish()
    elif mode=='check':
        local()
        from group import joined
        joined()
        import suites
        suites.run()
        audit()
        finish()
    else:
        raise SystemExit('use check, build, local, replay, bench, routes, maps, joined, audit or report')
