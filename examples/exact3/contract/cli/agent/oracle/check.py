import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, failures, finish, laser, oracle, repo,
                          run, rust, rustc, target, work)


def check_faces():
    for path in ('faces_cases.rs','faces.tsv','faces_test.in','values_test.in','replay.py'):
        shutil.copyfile(oracle/path,work/path)
    deps=('exact_plan','serde_json','sha2')
    run(2,'prepare',['python3',oracle/'prepare.py'])
    rustc('faces_cases','vectors',deps=deps)
    rows=run(2,'faces_answers',['./vectors'])
    assert rows==(oracle/'faces.tsv').read_text() and rows, 'changed Rust face vectors'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_faces',['python3','replay.py'])
    for module in ('values','faces'):
        path = module+'_test.lsrk'
        run(2,'replay_'+module,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc('faces_cases','sweep','--cfg','sweep','-L','native=.','-l','static=faces',deps=deps)
    run(2,'control_faces',['./sweep','control'])
    for name in ('type_text','tool_signature','face_digest'):
        response=run(2,'bypass_'+name,['./sweep',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text=run(2,'generated_faces',['./sweep'])
    match=re.search(r'seed (\w+) face_entries (\d+)',text)
    assert match and int(match[2])>=1_000_000
    evidence['rungs']['2'][-1].update(seed=match[1],per_entry=int(match[2]))


def check_projects():
    for path in ('projections.rs','projections.tsv','projection_replay.py'):
        shutil.copyfile(oracle/path,work/path)
    rustc('projections','projections','-L','native=.','-l','static=web','-l','static=mcp',
          deps=('serde_json','sha2'))
    rows=run(2,'projection_answers',['./projections'])
    assert rows==(oracle/'projections.tsv').read_text() and rows, 'changed Rust projections'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_projects',['python3','projection_replay.py'])
    for module in ('manifest_value','projection','web','mcp'):
        path=module+'_test.lsrk'
        run(2,'replay_'+module,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    run(2,'control_projects',['./projections','control'])
    for name in (work/'project_entries.txt').read_text().splitlines():
        response=run(2,'bypass_'+name,['./projections',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True


def main():
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk', *repo.glob('*.lsrk'), *(repo.parent/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path, work/path.name)
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    modules=('values','faces','manifest_value','projection','mcp','web')
    for module in modules:
        run(1,'verify_'+module,[laser,'verify',module+'.lsrk','--lean'])
        run(1,'build_'+module,[laser,'build',module+'.lsrk','--release','--lean','--emit-abi','abi',
                               '--static-lib','lib'+module+'.a'])
    check_faces()
    check_projects()
    for module in modules:
        audit(module)
    if not sys.argv[1:]:
        result=subprocess.run(['python3','-u','oracle/check.py','--suites','agent'],cwd=repo.parent)
        if result.returncode:
            failures.append('integration')
        report=json.loads((target/'contract-check/suites.json').read_text())
        assert report['integration_groups']==['agent'] and report['compiler_pin']==evidence['compiler_pin']
        evidence['rungs']['3']=report['rungs']['3']
        for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
            if k in report:
                evidence[k]=report[k]
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


finish(main)
