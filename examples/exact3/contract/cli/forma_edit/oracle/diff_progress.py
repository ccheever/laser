"""Run the newline progress probe before the potentially looping diff.

The default test order runs the public diff before its private helpers.
With a broken last-line step that order can hang in the suffix scan.
Use the same production inputs and full command, with a bounded helper
test ahead of the normal fast replay. Keep the two stages independently
reproducible and store the extra command and input alongside the ledger.
"""
import audit,verify,vendor
from stage import *
import csv,json

def check():
    for key in ('diff','line_loan'):sweep(key)

def sweep(key):
    name=key+'.lsrk'
    proof=here/(key+'-progress.json')
    stamp=audit.fingerprint(name)
    budget=key=='line_loan'
    helper=(here/('line_budget.lsrk' if budget else 'diff_tests.lsrk')).read_text()
    probe=helper+verify.wasm_driver(helper)[1]
    build=' && "$LASER" build trial.lsrk --target=wasm32 --lean --wasm-export laser_cli_fe_wasm -o tests.wasm && node wasm.js'
    fast='python3 -B fast.py probe.k'+build+' && python3 -B fast.py cases.k'+build
    run='python3 -B fast.py full.k full'+build
    if budget:
        fast='python3 -B line_budget.py > limited.k && cat probe.k >> limited.k && '+fast.replace('fast.py probe.k','fast.py limited.k')
    meta=dict(inputs=stamp,script=audit.sha(Path(__file__).read_bytes()),probe=audit.sha(probe.encode()),fast=fast,run=run)
    if budget:meta['generator']=audit.sha((here/'line_budget.py').read_bytes())
    stored=work/(name+'.sha256')
    cached,rows=audit.cached()
    if proof.exists() and json.loads(proof.read_text())==meta:
        if cached.get(name)==stamp or (stored.exists() and stored.read_text()==stamp and (work/(name+'.tsv')).exists()):return
    loc=work/('audit-'+key+'-progress')
    loc.mkdir(exist_ok=True,parents=True)
    for p in [Path('sources.txt'),*Path('vendor/base').glob('*.lsrk'),*Path('.').glob('*.lsrk'),here/'fast.py',here/'wasm.js']:
        shutil.copy(p,loc)
    if budget:shutil.copy(here/'line_budget.py',loc)
    vendor.stage_syntax(loc)
    cases,full,_=audit.prepared(name)
    for file,data in [('cases.k',cases),('probe.k',probe),('full.k',full)]:
        (loc/file).write_text(data)
    dest=loc/'results.tsv'
    dest.unlink(missing_ok=True)
    cmd=['kmutate',name,'--root','.','--jobs','2','--max',str(audit.SAMPLE),'--seed',str(audit.SEED),
         '--timeout','180','--fast',fast,'--run',run,'--out',str(dest)]
    r=subprocess.run(cmd,cwd=loc,env=dict(os.environ,TMPDIR=str(work)))
    assert r.returncode in (0,1) and dest.exists()
    with dest.open() as f:result=list(csv.DictReader(f,delimiter='\t'))
    assert len(result)==audit.SAMPLE and not audit.unexpected(result),audit.unexpected(result)
    shutil.copyfile(dest,work/(name+'.tsv'))
    stored.write_text(stamp)
    proof.write_text(json.dumps(meta,indent=2)+'\n')

if __name__=='__main__':check()
