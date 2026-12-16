"""Native K session experiment with the lead's layout and arena modules."""
import csv
import hashlib
import json
import runpy
import subprocess
import sys
from pathlib import Path

import section
from groups import fragment
from run import run, commands, compiler_pin, here, laser, scratch, test

folder=here/'prepare'
oracle=folder/'oracle'
plan=dict(probes={'tables':'lines/prepared.rs'})
section.folder=oracle
mode=sys.argv[1] if sys.argv[1:] else 'check'
if mode in ('record','check'):
    section.record(plan)
    if mode=='record':
        raise SystemExit()
    assert (scratch/'tables.bin').read_bytes()==(oracle/'vectors/tables.bin').read_bytes()
deps=['shared.lsrk','shared/checkpoints.lsrk','shared/breaks.lsrk','shared/retirement.lsrk',
      'shared/shape_wait.lsrk','shared/prepared_refs.lsrk','prepare/prepared.lsrk','prepare/lifetime.lsrk']
prefix='\n'.join(fragment(here/p) for p in deps)
source=fragment(folder/'tables.lsrk')
section.scratch=oracle/'vectors'
replay,counts,digests=section.replay(plan)
body=(oracle/'tables_test.lsrk').read_text()+replay[replay.index('\n@export_abi\nfn test_te_tables_0'):]
code=prefix+'\n'+source+'\n'
suite=code+body
target=scratch/'table_test'
target.mkdir(exist_ok=True)
cmd="""if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi
cat before tables.lsrk after > trial.lsrk &&
"$LASER" build trial.lsrk --target=wasm32 --release --lean -o replay.wasm && node wasm.mjs"""
digest=hashlib.sha256((compiler_pin()+suite+cmd).encode())
digest.update(Path(__file__).read_bytes())
digest.update((oracle/'wasm.mjs').read_bytes())
table=folder/'tables-mutations.tsv'
meta=folder/'tables-mutations.json'
if mode=='sweep':
    (target/'before').write_text(prefix+'\n')
    (target/'tables.lsrk').write_text(source)
    (target/'after').write_text('\n'+body)
    (target/'wasm.mjs').write_bytes((oracle/'wasm.mjs').read_bytes())
    result=subprocess.run(['kmutate','tables.lsrk','--root','.', '--run',cmd,'--max','40',
                           '--jobs','2','--out',str(table)],cwd=target)
    assert result.returncode in (0,1)
    meta.write_text(json.dumps(dict(inputs=digest.hexdigest(),pin=compiler_pin(),
        table=hashlib.sha256(table.read_bytes()).hexdigest()),indent=2)+'\n')
else:
    passed=test(suite,'tables_test')
    (scratch/'tables.lsrk').write_text(code)
    checks={}
    for platform in ('native64','wasm32'):
        target_flag='--target='+platform
        proof=json.loads(run(laser,'verify','tables.lsrk','--lean',target_flag,'--json'))
        assert proof['ok'] and proof['lean_certify_ok'] and proof['counterexamples']==0,proof['repair_queue']
        n=proof['lean_approved_sites']
        checks[platform]=dict(approved=n,residual=proof['lean_total_sites']-n)
        options=['--emit-abi','tables'] if platform=='native64' else ['-o','tables.wasm']
        run(laser,'build','tables.lsrk','--release','--lean',target_flag,*options)
    run(laser,'build','tables_test.lsrk','--release','--lean','--target=wasm32','-o','replay.wasm')
    wasm=int(run('node',oracle/'wasm.mjs'))
    assert wasm==passed
    if mode=='check':
        audit=json.loads(meta.read_text())
        assert audit['inputs']==digest.hexdigest()
        assert audit['table']==hashlib.sha256(table.read_bytes()).hexdigest()
        with table.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows
        survivors=[r for r in rows if r['result']!='refused']
        assert not survivors,survivors
        result=dict(commands=commands,lean=checks,wasm=wasm,passed_per_arm=passed,
                    vectors=counts,sha256=digests,sweep=audit,tried=len(rows),survivors=survivors)
        (scratch/'tables-result.json').write_text(json.dumps(result,indent=2)+'\n')
