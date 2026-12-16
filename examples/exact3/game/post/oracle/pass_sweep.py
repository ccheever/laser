"""File-local fingerprint and ordered command sweep."""
from hashlib import sha256
from pathlib import Path
import csv, json, os, subprocess, sys, tempfile

paths=['schedule.lsrk','passes.lsrk','oracle/pass_test.lsrk','oracle/pass_test.sh',
       'oracle/pass_empty.rs','oracle/pass_sweep.py']
paths+=sorted(str(p) for p in Path('vendor').rglob('*') if p.is_file())
def stamp():
    return dict(laser=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip(),
                sha256={p:sha256(Path(p).read_bytes()).hexdigest() for p in paths})
record=Path('oracle/sweep-passes.lsrk.json')
if sys.argv[1:]==['save']:
    before=stamp()
    root=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR']))
    dest=root/'pass.tsv'
    command='source "$LANE_ROOT/lane-env.sh"; bash oracle/pass_test.sh'
    done=subprocess.run(['kmutate','passes.lsrk','--root','.','--max','40','--jobs','2',
                         '--seed','7','--timeout','3600','--out',str(dest),'--fast',command,
                         '--run',command+' abi'],env=dict(os.environ,TMPDIR=str(root)))
    assert stamp()==before
    rows=list(csv.DictReader(dest.read_text().splitlines(),delimiter='\t'))
    assert rows
    record.write_text(json.dumps(dict(inputs=before,seed=7,maximum=40,runs=rows),indent=2)+'\n')
    done.check_returncode()
data=json.loads(record.read_text())
assert data['inputs']==stamp()
assert data['runs'] and all(r['result']=='refused' or r.get('equivalent') for r in data['runs'])
print(json.dumps(dict(seeded=len(data['runs']),refused=sum(r['result']=='refused' for r in data['runs']))))
