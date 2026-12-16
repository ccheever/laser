"""Replay surviving public-contract mutations against exact sizes on wasm."""
import csv,os,subprocess,tempfile,shutil,json
from pathlib import Path as P
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as folder:
    work=P(folder)
    shutil.copyfile('fields.lsrk',work/'fields.lsrk')
    lines=P('scene.lsrk').read_text().splitlines(keepends=True)
    def accepted(src):
        k=work/'scene.lsrk'
        k.write_text(''.join(src))
        subprocess.run([os.environ['LASER'],'build',k,'--target=wasm32','--release','--lean','-o',work/'scene.wasm'],check=True,stdout=subprocess.DEVNULL)
        r=subprocess.run(['node','oracle/edges.cjs',work/'scene.wasm'],capture_output=True,text=True)
        if r.returncode:
            assert 'AssertionError' in r.stderr,r.stderr
        return r.returncode==0
    assert accepted(lines)
    refused=[]
    for row in csv.DictReader(open('oracle/scene.tsv'),delimiter='\t'):
        n=int(row['line'])
        if n not in (5,20,29,52,53) or row['result']!='SURVIVED':continue
        bad=lines.copy()
        assert row['was'] in bad[n-1]
        bad[n-1]=bad[n-1].replace(row['was'],row['became'],1)
        if accepted(bad):raise RuntimeError(row)
        refused.append(n)
    assert len(refused)==5
    print(json.dumps(refused))
