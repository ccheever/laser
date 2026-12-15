"""Compare the CLI's Lean emission helpers with the original Rust."""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, failures, finish, laser, oracle, repo,
                          run, rust, rustc, target, work)

modules = ('strings','terms','zero')
deps = ('contract_syntax','contract_types')


def main():
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    run(2,'prepare',['python3',oracle/'prepare.py'])
    rustc('cases','proof_vectors',deps=deps)
    rows=run(2,'answers',['./proof_vectors'])
    assert rows==(oracle/'proofs.tsv').read_text() and rows, 'changed Rust proofs'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    for path in [*repo.glob('*.lsrk'),repo.parent/'vendor/base/text.lsrk',
                 *oracle.glob('*.in'),oracle/'proofs.tsv',oracle/'replay.py']:
        shutil.copyfile(path,work/path.name)
    run(2,'generate',['python3','replay.py'])
    for name in modules:
        run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
        run(1,'build_'+name,[laser,'build',name+'.lsrk','--symbol-prefix','cli_proof_',
            '--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'])
    for name in ('strings','terms'):
        test=name+'_test.lsrk'
        run(2,'replay_'+name,[laser,'test',test])
        assert evidence['rungs']['2'][-1]['passed']==(work/test).read_text().count('pub fn test_cli_')
    rustc('cases','proof_sweep','--cfg','compare','-Lnative=.','-lstatic=terms',
          '-lstatic=zero','-lstatic=strings',deps=deps)
    run(2,'control',['./proof_sweep','control'])
    for name in ('string','quoted_after','ty','record_names','lean_zero'):
        response=run(2,'bypass_'+name,['./proof_sweep',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text=run(2,'sweep',['./proof_sweep','sweep'])
    m=re.search(r'seed (\w+) cases (\d+) invalid (\d+) named (\d+)',text)
    assert m and int(m[2])>=1_000_000 and all(0<int(n)<int(m[2]) for n in m.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=m[1],per_entry=int(m[2]),invalid=int(m[3]),named=int(m[4]))
    for name in modules:
        audit(name)
    if not sys.argv[1:]:
        result=subprocess.run(['python3','-u','oracle/check.py','--suites','proof'],cwd=repo.parent)
        if result.returncode:
            failures.append('integration')
        report=json.loads((target/'contract-check/suites.json').read_text())
        assert report['integration_groups']==['proof'] and report['compiler_pin']==evidence['compiler_pin']
        evidence['rungs']['3']=report['rungs']['3']
        for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
            if k in report:
                evidence[k]=report[k]
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


finish(main)
