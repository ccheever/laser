import re, csv, os, hashlib, json, platform, subprocess, sys
from pathlib import Path
import check

w=check.w
def sweep():
    import cache
    files=[Path(f).stem for f in Path('order').read_text().splitlines()]
    current,pins,live,history=cache.refresh(w,files,identity()['compiler'])
    survivors={(r['file'],r['line'],r['change']) for r in csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t')}
    for r in live+history:
        assert r['result']=='refused' or (r['result']=='SURVIVED' and (r['file'],r['line'],r['was']+' to '+r['became']) in survivors),r
        assert r['source'].strip()==Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip(),r
    with Path('oracle/mutations.tsv').open('w') as handle:
        writer=csv.DictWriter(handle,fieldnames=list((live or history)[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        for name in files:
            writer.writerows(r for r in live+history if r['file']==name+'.lsrk')
    cache.index.write_text(json.dumps(pins,indent=2)+'\n')
    def counts(rows):
        return dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
                    equivalent=sum(r['result']=='SURVIVED' for r in rows),
                    pins={k:v['pin'] for k,v in pins.items() if any(r['file']==k+'.lsrk' for r in rows)})
    return dict(command='bash oracle/sweep.sh '+' '.join(current) if current else None,**counts(live),historical=counts(history))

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
    shared={path.name:hashlib.sha256(path.read_bytes()).hexdigest() for path in [*check.join.providers(),check.manifest_provider()]}
    return dict(providers=shared,compiler=pin,rust=os.environ['EXACT3_PIN'],laser_version=version,
                rustc=check.run('rustc','--version').strip(),host=platform.platform(),
                source_sha256=hashlib.sha256(check.source().encode()).hexdigest(),base=latest.name)

def archive(large=False):
    import archive_compare
    archive_compare.prepare(w)
    check.run('rustc','--edition=2021','-O',check.root/'oracle/archive_compare.rs','-L',w,'-lstatic=catalogue','-o','archive_compare')
    if large:
        size=int(check.run(w/'archive_compare','large'))
        assert size==1<<32
        return dict(command='./check.sh large',bytes=size)
    fixed,generated,offset=map(int,check.run(w/'archive_compare').split())
    assert fixed==179 and generated==5_400_000 and offset==1<<32
    return dict(command='rustc --edition=2021 -O oracle/archive_compare.rs -L $W -lstatic=catalogue -o $W/archive_compare && $W/archive_compare',fixed=fixed,generated=generated,streamed_bytes=offset)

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
    return dict(archive=archive(),loan_command="rustc --edition=2021 --cfg batch --cfg handoff -O oracle/loans.rs -L $W -lstatic=catalogue -o loans && ./loans",loan_exit=0,command="rustc --cfg compare -O oracle/isolated.rs -L $W -lstatic=catalogue -o compare && ./compare",watch_command="rustc --edition=2021 -O oracle/watch_compare.rs -L $W -lstatic=catalogue -o watch_compare && ./watch_compare",runner_command="rustc --edition=2021 -O oracle/runner_compare.rs -L $W -lstatic=catalogue -o runner_compare && ./runner_compare",runner_cases=runs,process_command="rustc --edition=2021 -O oracle/command_compare.rs -L $W -lstatic=catalogue -o command_compare && ./command_compare",process_cases=commands,generated_lookups=watched,generated_jobs=count,generated_lossy_stdout=count)

def standalone():
    report=identity()
    report['lean']=check.build()
    report['replay']=dict(command='laser test replay.lsrk --json --native-timeout-ms 3600000',passed=check.suite())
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
    if mode==['large']:
        check.build()
        info=archive(True)
        (w/'large.json').write_text(json.dumps(info))
        print(info)
        return
    if mode==['bench']:
        check.build()
        native()
        subprocess.run([sys.executable,"-B","oracle/bench.py"],check=True)
        return
    if mode!=['check']: raise ValueError(mode)
    import workspace, overlay, probe, targeted, return_check
    report=standalone()
    save(report)
    workspace.prepare()
    # The dispatcher fixture checks current_exe against root()/target.
    # The private copy is already beneath the requested output root.
    os.environ['CARGO_TARGET_DIR']=str(workspace.copy/'target')
    import manifest
    report['manifest']=manifest.differential(w,workspace.copy)
    report['reference']=workspace.harvest()
    save(report)
    report['baseline']=workspace.test('exact-apple-tool','baseline')
    assert workspace.complete(report['baseline']),report['baseline']
    save(report)
    report['integration']=overlay.integrate()
    if sys.platform!='darwin':
        report['not_run']=['Apple SDK metadata fixtures require macOS']
    if sys.platform=='darwin': report['metadata_replay']=manifest.replay(w)
    linked=report['integration'][-1]
    report['same_library_results']=workspace.same_results(report['baseline'],linked)
    save(report)
    overlay.install()
    report['adapter']=probe.run()
    save(report)
    report['mutations']=sweep()
    save(report)
    report['targeted']=targeted.run()
    save(report)
    report['rust_substitutions']=return_check.run()
    save(report)
    if report['adapter']['refused']!=len(report['adapter']['bypasses']):
        raise SystemExit(1)
    if not report['same_library_results'] or not all(r['exit']==0 and r.get('passed',0)>0 for r in report['integration'][:-1]):
        raise SystemExit(1)

if __name__=='__main__': main()
