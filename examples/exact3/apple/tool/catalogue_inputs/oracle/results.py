import re, csv, os, hashlib, json, platform, subprocess, sys
from pathlib import Path
import check

w=check.w
def sweep():
    files=[Path(f).stem for f in Path('order').read_text().splitlines()]
    subprocess.run(['bash','oracle/sweep.sh',*files],check=True)
    return mutations()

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
        assert path.read_bytes()==(latest/path.relative_to("vendor/base")).read_bytes(),path
        print(path,"matches base",latest.name,flush=True)
    version=check.run(check.laser,'--version').strip()
    pin=re.search(r'git=([a-f0-9]{40})',version)[1]
    if os.environ.get('K_PIN') and os.environ['K_PIN']!=pin:
        raise RuntimeError('compiler differs from the lane pin')
    return dict(compiler=pin,rust=os.environ['EXACT3_PIN'],laser_version=version,
                rustc=check.run('rustc','--version').strip(),host=platform.platform(),
                source_sha256=hashlib.sha256(check.source().encode()).hexdigest(),base=latest.name)

def native():
    check.run('rustc',check.root/'oracle/isolated.rs','-o','isolated')
    assert check.run(w/'isolated')==Path('oracle/jobs.tsv').read_text()
    check.run("rustc","--edition=2021","--cfg","compare","-O",check.root/"oracle/isolated.rs","-L",w,"-lstatic=catalogue","-o","compare")
    count=int(check.run(w/"compare"))
    return dict(command="rustc --cfg compare -O oracle/isolated.rs -L $W -lstatic=catalogue -o compare && ./compare",generated_jobs=count,generated_lossy_stdout=count)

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
