"""Reproduce the Rust reader transcripts, K replays and negative controls."""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, failures, finish, laser, oracle, repo,
                          run, rust, target, work)

readers=('tokens','keywords','literals','keys','escape')


def replay(name):
    file=name+'_test.lsrk'
    run(2,'replay_'+name,[laser,'test',file])
    assert evidence['rungs']['2'][-1]['passed']==(work/file).read_text().count('pub fn test_cli_')


def check_readers():
    for path in ('replay.py','readers.tsv','escape_test.in','literals_test.in','keys_test.in'):
        shutil.copyfile(oracle/path,work/path)
    run(2,'prepare_readers',['python3',oracle/'prepare.py'])
    args=['rustc','--edition=2024','-O','reader_cases.rs']
    run(2,'compile_reader_vectors',[*args,'-o','reader_vectors'])
    rows=run(2,'reader_answers',['./reader_vectors'])
    assert rows==(oracle/'readers.tsv').read_text() and rows, 'changed Rust reader answers'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_readers',['python3','replay.py'])
    for name in ('literals','keys','escape'):
        replay(name)
    run(2,'compile_reader_sweep',[*args,'-o','reader_sweep','--cfg','sweep','-Lnative=.',
        '-lstatic=literals','-lstatic=keys','-lstatic=escape'])
    run(2,'control_readers',['./reader_sweep','control'])
    for name in ('literals','keys','decode_grant'):
        response=run(2,'bypass_'+name,['./reader_sweep',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text=run(2,'generated_readers',['./reader_sweep'])
    m=re.search(r'seed (\w+) cases (\d+) unknown (\d+) (\d+) (\d+) invalid (\d+)',text)
    assert m and int(m[2])>=1_000_000 and all(0<int(n)<int(m[2]) for n in m.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=m[1],per_reader=int(m[2]),unknown_literals=int(m[3]),
        unknown_escapes=int(m[4]),unknown_keys=int(m[5]),invalid_utf8=int(m[6]))


def main():
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk', *repo.glob('*.lsrk'),
                 *(repo.parent/'vendor/base'/(n+'.lsrk') for n in ('text','radix'))]:
        shutil.copyfile(path,work/path.name)
    for name in readers:
        run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
        run(1,'build_'+name,[laser,'build',name+'.lsrk','--symbol-prefix','cli_grants_',
            '--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'])
    check_readers()
    for name in readers:
        audit(name)
    if not sys.argv[1:]:
        result=subprocess.run(['python3','-u','oracle/check.py','--suites','grants'],cwd=repo.parent)
        if result.returncode:
            failures.append('integration')
        report=json.loads((target/'contract-check/suites.json').read_text())
        assert report['integration_groups']==['grants'] and report['compiler_pin']==evidence['compiler_pin']
        evidence['rungs']['3']=report['rungs']['3']
        for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
            if k in report:
                evidence[k]=report[k]
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


finish(main)
