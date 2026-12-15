"""Repeat the unmodified publisher assertion with the original run's binaries."""
from artifacts import report as artifact
from pathlib import Path
import os, re, json, hashlib, subprocess
from collections import Counter

def repeat_anchors(work):
    name='anchors_update_with_zero_record_commits_and_hidden_view_rests'
    flags=['--exact',name,'--test-threads=1']
    arms={}
    for tag,number in [('stock','stock'),('integrated','exact-apple-world')]:
        log=(work/f'{number}.log').read_text()
        match=re.search(r'Running tests/world_host.rs \((.+)\)',log)
        assert match and name in log
        binary=Path(match[1])
        assert binary.name.startswith('world_host-') and binary.is_relative_to(work.parent)
        arms[tag]=binary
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
    data=dict(test=name,flags=flags,source_sha256=hashlib.sha256((work/'world.lsrk').read_bytes()).hexdigest(),
        rust_pin=os.environ['EXACT3_PIN'],compiler_pin=os.environ['K_PIN'],passed=counts,results=rows)
    artifact('anchors.json').write_text(json.dumps(data,indent=2)+'\n')
    print('anchor test passes out of 20 per arm',counts,flush=True)
    return all(row['ok'] for row in rows)

if __name__=='__main__':
    raise SystemExit(int(not repeat_anchors(Path(os.environ['CARGO_TARGET_DIR']).resolve()/'aw')))
