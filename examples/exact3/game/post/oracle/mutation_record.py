"""Keep the file and environment fingerprints with each independent sweep."""
from pathlib import Path
from hashlib import sha256
import os,sys,subprocess,json,csv
files=Path('modules').read_text().split()+['stage.lsrk','owner.lsrk','types.lsrk']
paths=files+['modules','oracle/'+ 'vectors', 'oracle/replay.py', 'oracle/mutant.sh',
             'oracle/mutations.sh','oracle/join.sh','oracle/private.lsrk','oracle/stage.sh',
             'oracle/store.sh','oracle/store.rs','oracle/mutation_record.py']
paths+=sorted(str(p) for p in Path('vendor').rglob('*') if p.is_file())
hashes={path:sha256(Path(path).read_bytes()).hexdigest() for path in paths}
compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
assert os.environ['K_PIN'] in compiler
stamp={'laser':compiler,'sha256':hashes}
record=Path('oracle/mutation-sample.json')
if len(sys.argv)==1:
    saved=json.loads(record.read_text())
    assert saved['inputs']==stamp, 'stale sample, run bash oracle/mutations.sh'
    assert set(saved['runs'])==set(files)
    trials=[trial for rows in saved['runs'].values() for trial in rows]
    assert trials and all(row['result']=='refused' for row in trials)
    print(len(trials))
elif sys.argv[1]=='start':
    (Path(os.environ['TMPDIR'])/'inputs.json').write_text(json.dumps(stamp))
elif sys.argv[1]=='save':
    src=Path(os.environ['TMPDIR'])
    assert json.loads((src/'inputs.json').read_text())==stamp
    runs={}
    for file in files:
        rows=list(csv.DictReader((src/(file+'.tsv')).read_text().splitlines(),delimiter='\t'))
        assert all(row['result']=='refused' for row in rows)
        runs[file]=rows
    data=dict(inputs=stamp,seed=7,maximum=int(os.environ.get('GP_MUTANTS',1)),runs=runs)
    record.write_text(json.dumps(data,indent=2)+'\n')
