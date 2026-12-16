import extended
import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'forma_server'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
rust = Path(env['RUST_TREE']).resolve() / 'contract/cli'
laser = env['LASER']
report = dict(host=platform.platform(), exact3_pin=env['EXACT3_PIN'],
              compiler_pin=subprocess.check_output([laser,'--version'], text=True).split('git=')[1].split()[0],
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1':[], '2':[], '3':[]})

def save():
    Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')

def run(rung, *cmd, cwd=work):
    command=' '.join(str(x) for x in cmd).replace(laser,'$LASER').replace(str(root),'$GROUP').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    print(command)
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    rec=dict(command=command,exit=p.returncode)
    report['rungs'][str(rung)].append(rec)
    if p.returncode:
        rec['failure']=p.stdout[-3000:]
        save()
        sys.exit(rec['failure'])
    if m:=re.search(r'(?:LEAN |  )(\d+)/(\d+)',p.stdout):
        rec.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if cmd[0]==laser and '--owner' in cmd:
        owner=json.loads(p.stdout)
        assert owner['verification_mode']=='lean4'
        counts=owner['lean_ir']
        rec.update(approved=counts['approved'],residual=counts['total']-counts['approved'])
    if cmd[0]==laser and cmd[1]=='test':
        obj=json.loads(p.stdout)
        [entry]=obj['entries']
        assert obj['ok'] and not obj['entry_errors'] and entry['status']=='complete' and entry['path']==cmd[2]
        expected=re.findall(r'(?m)^pub fn (test_\w+)\(', (work/cmd[2]).read_text())
        assert sorted(expected)==sorted(t['name'] for t in entry['tests'] if t['status']=='passed')
        assert len(expected)==obj['passed']>0
        rec['passed']=len(expected)
    print(rec)
    return p.stdout

from vectors import replay,extra

def capture():
    src=(rust/'src/forma_serve.rs').read_text()
    tests=(rust/'tests/it/forma_serve.rs').read_text()
    small=tests[tests.index('const SMALL:'):].split('";',1)[0]+'";'
    (work/'reference.rs').write_text(small+'\n'+src[src.index('fn read_line('):src.index('/// The digest')])
    shutil.copy('oracle/capture.rs',work)
    extended.tools(rust,work,report)
    run(2,'rustc','--edition=2021','@link.rsp','capture.rs' ,'-o','capture')
    return ''.join(line.rstrip()+'\n' for line in run(2,'./capture').splitlines())

def reviewed(audit,primary):
    import review
    cache=Path('oracle/reviewed.json')
    key=hashlib.sha256(review.tests().encode())
    for p in ['oracle/review.py','mutation-survivors.tsv']:
        key.update(Path(p).read_bytes())
    for row in primary:
        key.update((row['hash']+row['table_hash']).encode())
    if cache.exists():
        old=json.loads(cache.read_text())
        if old['hash']==key.hexdigest():
            print('Verified mutation follow-up inputs',old['hash'])
            return old
    data=review.verify(audit,primary)
    data['hash']=key.hexdigest()
    if not data['survived']:
        cache.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    latest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
    for f in Path('vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(latest/f.name).read_bytes(), f
        shutil.copy(f,work)
    for f in Path('vendor/forma_emit').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../forma_emit')/f.name).read_bytes(), f
    print('base snapshot',latest.name)
    report['base_snapshot']=latest.name
    src='\n'.join(Path(p).read_text() for p in ['imports']+Path('order').read_text().split())
    src='from "number.lsrk" import base_digits\n'+src
    src+='\n'+Path('presentation.lsrk').read_text()+Path('diagnostics.lsrk').read_text()
    (work/'server.lsrk').write_text(src)
    run(1,laser,'build','server.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libserver.a')
    import history, direct
    direct.build(work,run)
    import slots
    slots.build(work,run)
    history_src=history.build(work,run)
    if sys.argv[1:]==['build']:
        sys.exit(0)
    vectors=capture()
    path=Path('oracle/vectors.txt')
    if sys.argv[1:]==['capture']: path.write_text(vectors)
    assert path.read_text()==vectors
    report['vectors']=len(vectors.splitlines())
    import review
    from bench_report import summarize
    report['baseline']=summarize(Path('samples.txt').read_text())
    import presentation, cli_generated, diagnostics
    tests=replay(vectors)+extra()+review.tests()+presentation.cases()+diagnostics.cases()+Path('oracle/diagnostics_limits.lsrk').read_text()
    (work/'tests.lsrk').write_text(src+tests)
    run(2,laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000')
    from fast import wasm
    report["wasm"]=wasm(work,src,tests,run)
    history.compare(work,run,report,history_src)
    history.generated(work,rust,run,report,1000000 if sys.argv[1:] in ([],['collect']) else 1024)
    cli_generated.generated(work,rust,run,report,1000000 if sys.argv[1:] in ([],['collect']) else 4096)
    direct.replay(work,rust,run,report,1000000 if sys.argv[1:] in ([],['collect']) else 4096)
    slots.replay(work,rust,run,report)
    if not sys.argv[1:]: save()
    import controls
    controls.verify(work,rust,run,report)
    if sys.argv[1:]==['bench']:
        shutil.copy('oracle/adapter/line.rs',work)
        shutil.copy('oracle/bench.rs',work)
        run(2,'rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=server','-o','bench')
        result=run(2,'./bench')
        print(result)
        Path('samples.txt').write_text(result)

    if sys.argv[1:] in ([],['collect']):
        import integration, mutate
        try:
            if not sys.argv[1:]:
                integration.verify(report,work)
            else:
                integration.compare(report,work)
        finally:
            save()
        names=[Path(n).stem for n in Path('order').read_text().split() if not n.startswith('vendor/')]
        report['mutations']=mutate.verify(names,report['compiler_pin'])
        save()
        audit=work/'audit'
        audit.mkdir(exist_ok=True)
        for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,audit)
        report['review']=reviewed(audit,report['mutations'])
        report['history_mutations']=history.sweep(report['compiler_pin'])
        save()
        import last_receipt
        report['history_review']=last_receipt.verify(report)
        save()
        report['presentation_mutations']=presentation.sweep(report['compiler_pin'])
        report['diagnostics_mutations']=diagnostics.sweep(report['compiler_pin'])
        save()
        import diagnostics_review
        report['diagnostics_review']=diagnostics_review.verify(report['diagnostics_mutations'])
        save()
        if not report['diagnostics_review']['complete']:
            sys.exit('Review diagnostics mutations.')
        save()
        if report['presentation_mutations']['refused']!=report['presentation_mutations']['seeded']:
            sys.exit('Review presentation mutations.')
        if report['review']['survived'] or report['history_mutations']['refused']+report['history_review']['refused']!=report['history_mutations']['seeded']:
            sys.exit('Mutation survivors require review. See oracle/mutations/.')
        if not report['integrated']:
            print('Stock and adapter agree on failures. Rung 3 remains open.')
    elif sys.argv[1:] not in (['bench'],['capture'],['unit']):
        sys.exit('usage: check.sh [build|bench|unit|capture|collect]')
