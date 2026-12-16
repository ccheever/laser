"""Repeat the frame assertion after both independent publications."""
from artifacts import report as artifact
from pathlib import Path
from paths import executable
import os, json, hashlib, subprocess
from collections import Counter

def repeat_anchors(work):
    name='anchors_update_with_zero_record_commits_and_hidden_view_rests'
    flags=['--exact',name,'--test-threads=1']
    from check import tree
    arms={}
    original=(Path(os.environ['RUST_TREE'])/'apple/world/tests/world_host.rs').read_text()
    assertion='    assert!(session.frame_count() >= 2);'
    assert original.count(assertion)==1
    # Anchors arrive during frame(), prior to the executor's Picture.
    # Wait for both publications in repeat-only copies. Preserve the assertion.
    wait='    until(|| (session.frame_count() >= 2).then_some(())).expect("second frame accounted");\n'
    repeat=original.replace(assertion,wait+assertion)
    assert repeat.replace(wait,'')==original
    builds=[]
    for tag,number in [('stock','stock'),('integrated','exact-apple-world')]:
        log=(work/f'{number}.log').read_text()
        assert name in log
        executable(log,r'Running tests/world_host.rs \((.+)\)','world_host',work.parent)
        root=tree('reference') if tag=='stock' else work/'integrated'
        tests=root/'apple/world/tests'
        assert (tests/'world_host.rs').read_text()==original
        stem='aw_anchor_'+tag
        path=tests/(stem+'.rs')
        path.write_text(repeat)
        cmd=['cargo','test','--offline','--locked','-p','exact-apple-world',
             '--test',stem,'--no-run','--message-format=json']
        try:
            p=subprocess.run(cmd,cwd=root/'game',capture_output=True,text=True)
            (work/f'build-anchor-{tag}.log').write_text(p.stdout+p.stderr)
            p.check_returncode()
            files=[r['executable'] for r in map(json.loads,p.stdout.splitlines())
                   if r.get('reason')=='compiler-artifact' and r['target']['name']==stem and r['executable']]
            binary,=files
            arms[tag]=executable(binary,r'^(.+)$',stem,work.parent)
            builds.append(cmd)
        finally:
            path.unlink()
    rows=[]
    labels=['stock','integrated','traced']
    for i in range(20):
        start=i%len(labels)
        for label in labels[start:]+labels[:start]:
            tag='integrated' if label=='traced' else label
            root=work/'integrated' if tag=='integrated' else Path(os.environ['RUST_TREE'])
            env=os.environ.copy()
            env.pop('AW_TRACE',None)
            trace=work/'anchors.hits'
            if label=='traced':
                trace.unlink(missing_ok=True)
                env['AW_TRACE']=str(trace)
            p=subprocess.run([arms[tag],*flags],cwd=root/'apple/world',env=env,capture_output=True,text=True)
            log=p.stdout+p.stderr
            assert 'test '+name+' ... ' in log
            if label=='traced':assert name+'\t' in trace.read_text()
            row=dict(trial=i,arm=label,ok=p.returncode==0)
            if p.returncode:
                row['diagnostics']=[line.replace(str(root),'$ROOT') for line in log.splitlines()
                                    if 'panicked at' in line or line.startswith(('assertion','  left:', ' right:'))]
            rows.append(row)
    counts=dict(Counter(row['arm'] for row in rows if row['ok']))
    data=dict(test=name,flags=flags,commands=builds,wait=wait.strip(),
        repeat_sha256=hashlib.sha256(repeat.encode()).hexdigest(),source_sha256=hashlib.sha256((work/'world.lsrk').read_bytes()).hexdigest(),
        rust_pin=os.environ['EXACT3_PIN'],compiler_pin=os.environ['K_PIN'],passed=counts,results=rows)
    artifact('anchors.json').write_text(json.dumps(data,indent=2)+'\n')
    print('anchor test passes out of 20 per arm',counts,flush=True)
    return all(row['ok'] for row in rows)

if __name__=='__main__':
    raise SystemExit(int(not repeat_anchors(Path(os.environ['CARGO_TARGET_DIR']).resolve()/'aw')))
