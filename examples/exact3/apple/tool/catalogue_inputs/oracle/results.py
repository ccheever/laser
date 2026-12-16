import re, csv, os, hashlib, json, platform, subprocess, sys
from pathlib import Path
import check

w=check.w
def sweep(measured=()):
    import cache
    files=[Path(f).stem for f in Path('order').read_text().splitlines()]
    pins=cache.refresh(w,files,identity()['compiler'],measured)
    result=mutations()
    cache.index.write_text(json.dumps(pins,indent=2)+'\n')
    result['pins']={name:v['pin'] for name,v in pins.items()}
    return result

def mutations():
    files=[Path(f).stem for f in Path('order').read_text().splitlines()]
    survivors={(r['file'],r['line'],r['change']) for r in csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t')}
    tested=[]
    for name in files:
        rows=list(csv.DictReader((w/(name+'.tsv')).open(),delimiter='\t'))
        assert rows and all(r['file']==name+'.lsrk' for r in rows)
        for r in rows:
            assert r['result']=='refused' or (r['result']=='SURVIVED' and (r['file'],r['line'],r['was']+' to '+r['became']) in survivors),r
            assert r['source'].strip()==Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip(),r
            tested.append(r)
    with Path('oracle/mutations.tsv').open('w') as handle:
        writer=csv.DictWriter(handle,fieldnames=list(tested[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(tested)
    return dict(command='bash oracle/sweep.sh '+' '.join(files),seeded=len(tested),refused=sum(r['result']=='refused' for r in tested),equivalent=sum(r['result']=='SURVIVED' for r in tested))

def identity():
    base=Path("../../../base/snapshot")
    latest=sorted(d for d in base.iterdir() if d.is_dir() and d.name.isdigit())[-1]
    for path in Path('vendor/base').rglob('*.lsrk'):
        relative=path.relative_to("vendor/base")
        if relative.parts[0].isdigit():
            relative=Path(*relative.parts[1:])
        assert path.read_bytes()==(latest/relative).read_bytes(),path
        print(path,"matches base",latest.name,flush=True)
    version=check.run(check.laser,'--version').strip()
    pin=re.search(r'git=([a-f0-9]{40})',version)[1]
    if os.environ.get('K_PIN') and os.environ['K_PIN']!=pin:
        raise RuntimeError('compiler differs from the lane pin')
    shared={path.name:hashlib.sha256(path.read_bytes()).hexdigest() for path in check.join.providers()}
    return dict(providers=shared,compiler=pin,rust=os.environ['EXACT3_PIN'],laser_version=version,
                rustc=check.run('rustc','--version').strip(),host=platform.platform(),
                source_sha256=hashlib.sha256(check.source().encode()).hexdigest(),base=latest.name)

def native():
    check.run('rustc',check.root/'oracle/isolated.rs','-o','isolated')
    assert check.run(w/'isolated')==Path('oracle/jobs.tsv').read_text()
    check.run("rustc","--edition=2021","--cfg","compare","-O",check.root/"oracle/isolated.rs","-L",w,"-lstatic=catalogue","-o","compare")
    count=int(check.run(w/"compare"))
    check.run("rustc","--edition=2021","-O",check.root/"oracle/watch_compare.rs","-L",w,"-lstatic=catalogue","-o","watch_compare")
    watched=int(check.run(w/"watch_compare"))
    assert watched==1_000_000
    check.run("rustc","--edition=2021","-O",check.root/"oracle/runner_compare.rs","-L",w,"-lstatic=catalogue","-o","runner_compare")
    runs=int(check.run(w/"runner_compare"))
    assert runs==10_002
    check.run("rustc","--edition=2021","-O",check.root/"oracle/command_compare.rs","-L",w,"-lstatic=catalogue","-o","command_compare")
    commands=int(check.run(w/"command_compare"))
    assert commands==120
    check.run("rustc","--edition=2021","--cfg","batch","--cfg","handoff","-O",check.root/"oracle/loans.rs","-L",w,"-lstatic=catalogue","-o","loans")
    check.run(w/"loans")
    return dict(loan_command="rustc --edition=2021 --cfg batch --cfg handoff -O oracle/loans.rs -L $W -lstatic=catalogue -o loans && ./loans",loan_exit=0,command="rustc --cfg compare -O oracle/isolated.rs -L $W -lstatic=catalogue -o compare && ./compare",watch_command="rustc --edition=2021 -O oracle/watch_compare.rs -L $W -lstatic=catalogue -o watch_compare && ./watch_compare",runner_command="rustc --edition=2021 -O oracle/runner_compare.rs -L $W -lstatic=catalogue -o runner_compare && ./runner_compare",runner_cases=runs,process_command="rustc --edition=2021 -O oracle/command_compare.rs -L $W -lstatic=catalogue -o command_compare && ./command_compare",process_cases=commands,generated_lookups=watched,generated_jobs=count,generated_lossy_stdout=count)

def standalone():
    report=identity()
    report['lean']=check.build()
    report['replay']=dict(command='laser test replay.lsrk',passed=check.suite())
    report['wasm']=check.wasm()
    report['native']=native()
    (w/'standalone.json').write_text(json.dumps(report,indent=2)+'\n')
    return report

def save(report):
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

def main():
    mode=sys.argv[1:] or ['check']
    if mode==['replay']: check.suite(); return
    if mode==['build']: print(check.build()); return
    if mode==['bench']:
        check.build()
        native()
        subprocess.run([sys.executable,"-B","oracle/bench.py"],check=True)
        return
    if mode!=['check']: raise ValueError(mode)
    import workspace, overlay, probe, targeted
    report=standalone()
    save(report)
    report['mutations']=sweep()
    save(report)
    report['targeted']=targeted.run()
    save(report)
    workspace.prepare()
    # The dispatcher fixture checks current_exe against root()/target.
    # The private copy is already beneath the requested output root.
    os.environ['CARGO_TARGET_DIR']=str(workspace.copy/'target')
    report['reference']=workspace.harvest()
    save(report)
    ratchet='ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result'
    report['baseline']=workspace.test('exact-apple-tool','baseline',['--exact',ratchet])
    save(report)
    report['integration']=overlay.integrate()
    save(report)
    overlay.install()
    report['adapter']=probe.run()
    save(report)
    if report['adapter']['refused']!=len(report['adapter']['bypasses']):
        raise SystemExit(1)
    if not all(r['exit']==0 and r.get('passed',0)>0 for r in report['integration']):
        raise SystemExit(1)

if __name__=='__main__': main()
