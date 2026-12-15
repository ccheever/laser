"""Exercise the existing stock and integrated binaries without rebuilding them."""
from artifacts import report as artifact
from pathlib import Path
import os, re, json, hashlib, subprocess

def repeat(work):
    name='m3_m4_rendered_world_rests_when_hidden_and_recovers_after_suspend'
    flags=['--exact',name,'--test-threads=1']
    import sys
    if sys.platform!='darwin':
        artifact('resume.json').write_text(json.dumps(dict(skipped=[name],reason='macOS only'))+'\n')
        return True
    arms={}
    for tag,number in [('stock','stock'),('integrated','exact-apple-world')]:
        log=(work/f'{number}.log').read_text()
        match=re.search(r'Running tests/d33_and_m3_m4.rs \((.+)\)',log)
        assert match and name in log
        binary=Path(match[1])
        assert binary.name.startswith('d33_and_m3_m4-') and binary.is_relative_to(work.parent)
        arms[tag]=binary
    rows=[]
    for i in range(3):
        for tag in (['stock','integrated'] if i%2==0 else ['integrated','stock']):
            root=work/'integrated' if tag=='integrated' else Path(os.environ['RUST_TREE'])
            p=subprocess.run([arms[tag],*flags],cwd=root/'apple/world',capture_output=True,text=True)
            log=p.stdout+p.stderr
            (work/f'resume-{i}-{tag}.log').write_text(log)
            assert 'test '+name+' ... ' in log
            rows.append(dict(pair=i,arm=tag,ok=p.returncode==0,diagnostics=[
                x for x in log.splitlines() if x.startswith(('M3:', 'M4:', 'error:'))]))
            print(rows[-1],flush=True)
    data=dict(test=name,flags=flags,source_sha256=hashlib.sha256((work/'world.lsrk').read_bytes()).hexdigest(),
        rust_pin=os.environ['EXACT3_PIN'],compiler_pin=os.environ['K_PIN'],results=rows)
    artifact('resume.json').write_text(json.dumps(data,indent=2)+'\n')
    return all(row['ok'] for row in rows)

if __name__=='__main__':
    from anchors import repeat_anchors
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'aw'
    resume=repeat(work)
    anchors=repeat_anchors(work)
    raise SystemExit(int(not (resume and anchors)))
