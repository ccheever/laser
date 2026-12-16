import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from mutations import audit, stage
from arena_wasm import arena_commands
from wasm import commands, cases
from group_runner import (evidence, failures, finish, laser, oracle, repo,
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
        replay(module)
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


def check_boundaries():
    out=run(2,'binding_boundaries',['./projections','boundaries'])
    counts=re.fullmatch(r'capacity (\d+) finite_bits (\d+) nonfinite_null (\d+) paged (\d+) large_bytes (\d+)\s*',out)
    assert counts and all(int(n)>0 for n in counts.groups()) and int(counts[5])>(8<<20)
    evidence['rungs']['2'][-1].update(capacity=int(counts[1]),finite_bits=int(counts[2]),
                                      nonfinite_null=int(counts[3]),paged=int(counts[4]),
                                      large_bytes=int(counts[5]))


def check_projects():
    for path in ('projections.rs','projections.tsv','projection_replay.py','web_test.in'):
        shutil.copyfile(oracle/path,work/path)
    rustc('projections','projections','-L','native=.','-l','static=web','-l','static=mcp',
          deps=('serde_json','sha2','exact_plan'))
    check_boundaries()
    rows=run(2,'projection_answers',['./projections'])
    selected=''.join(v for v in rows.splitlines(True) if v.startswith('selected\t'))
    rows=''.join(v for v in rows.splitlines(True) if not v.startswith('selected\t'))
    assert selected==(oracle/'web_rows/tuples.tsv').read_text() and selected, 'changed public web tuples'
    (work/'web_rows.tsv').write_text(selected)
    evidence['rungs']['2'][-1]['public_tuples']=len(selected.splitlines())
    assert rows==(oracle/'projections.tsv').read_text() and rows, 'changed Rust projections'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_projects',['python3','projection_replay.py'])
    for module in ('manifest_value','projection','web','mcp'):
        replay(module)
    run(2,'generate_web_rows',['python3',oracle/'web_replay.py'])
    replay('web_rows')
    run(2,'control_projects',['./projections','control'])
    for name in (work/'project_entries.txt').read_text().splitlines():
        response=run(2,'bypass_'+name,['./projections',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True


def replay(module):
    path=module+'_test.lsrk'
    tests=cases(work/path)
    report=json.loads(run(2,'replay_'+module,[laser,'test',path,'--pilot-fuel','200000000','--json']))
    assert report['ok'] and report['failed']==0 and report['entry_errors']==0
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    entry,=report['entries']
    assert entry['path']==path and entry['status']=='complete'
    assert [test['name'] for test in entry['tests'] if test['status']=='passed']==tests
    assert report['passed']==len(tests)
    evidence['rungs']['2'][-1].update(passed=len(tests),tests=len(tests),arms=report['arms'])
    builder=arena_commands if module in ('web','web_rows','projection','agent_manifest') else commands
    build,execute=builder(str(work/module),'--release')
    run(1,'wasm_build_'+module,build)
    names=run(2,'wasm_replay_'+module,execute)
    assert names.splitlines()==tests
    evidence['rungs']['2'][-1].update(passed=len(tests),tests=len(tests),target='wasm32')


def check_reader():
    for path in ('reader.rs','reader.tsv','reader_replay.py'):
        shutil.copyfile(oracle/path,work/path)
    deps=('serde_json','sha2','exact_plan')
    rustc('reader','reader_vectors',deps=deps)
    rows=run(2,'reader_answers',['./reader_vectors'])
    assert rows==(oracle/'reader.tsv').read_text() and rows, 'changed Rust JSON vectors'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_reader',['python3','reader_replay.py'])
    replay('face_read')
    rustc('reader','reader_sweep','--cfg','sweep','-L','native=.','-l','static=face_read',
          '-l','static=values',deps=deps)
    text=run(2,'generated_reader',['./reader_sweep'])
    match=re.search(r'seed (\w+) face_read (\d+) errors (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[4])<=int(match[3])<int(match[2])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),errors=int(match[3]),
                                    invalid_utf8=int(match[4]))


def check_effects():
    for path in ('effects_cases.rs','effects.tsv','effects_replay.py'):
        shutil.copyfile(oracle/path,work/path)
    rustc('effects_cases','effects_cases','-L','native=.','-l','static=effects',
          deps=('exact_plan','exact_plan_analysis','serde_json'))
    rows=run(2,'effects_answers',['./effects_cases','vectors'])
    assert rows==(oracle/'effects.tsv').read_text() and rows, 'changed tool scan results'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_effects',['python3','effects_replay.py'])
    replay('effects')
    text=run(2,'generated_effects',['./effects_cases'])
    match=re.search(r'seed (\w+) effects (\d+) sends (\d+)',text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[3])<int(match[2])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),sends=int(match[3]))


def check_m5(rows):
    # The audit's one-character fault must fail exactly the two container
    # rows, with completed executions on all three arms.
    directory=work/'audit-m5'
    stage('agent_manifest',directory)
    path=directory/'agent_manifest.lsrk'
    src=path.read_text()
    assert src.count('if face[tag]!=6:')==1
    path.write_text(src.replace('if face[tag]!=6:', 'if face[tag]<6:'))
    expected={}
    for i,line in enumerate(rows.splitlines()):
        _,text,*_,ok,answer=line.split('\t')
        for raw in (b'{"digest":{}}', b'{"digest":[]}'):
            if raw in bytes.fromhex(text):
                assert ok=='0' and bytes.fromhex(answer)==b"tool `addNote` face `digest` must be a string"
                assert raw not in expected
                expected[raw]='test_cli_plan_'+str(i)
    assert len(expected)==2
    result=json.loads(run(2,'reject_m5',[laser,'test','agent_manifest_test.lsrk',
                          '--pilot-fuel','200000000','--json'],cwd=directory,exits=(1,)))
    assert result['failed']==2 and not result['entry_errors'] and not result['fuel_exhausted']
    assert result['passed']+2==len(cases(directory/'agent_manifest_test.lsrk'))
    assert {f['test'] for f in result['failures']}==set(expected.values())
    for f in result['failures']:
        assert f['pilot']=='Ok(0)' and f['o3_success'] and f['checked_success']
        assert all(f[arm]==f['test']+' 0 0' for arm in ('native-o3','native-asan-ubsan'))
    evidence['rungs']['2'][-1].update(refused=True,failed_tests=sorted(expected.values()),
                                     arms=result['arms'])


def witnessed(text):
    rows,summary=text.rstrip('\n').rsplit('\n',1)
    match=re.fullmatch(r'witness (\d+) (\d+) (\d+) (\d+)',summary)
    assert match
    ok,err,marked_ok,marked_err=map(int,match.groups())
    assert ok>0 and err>0
    assert marked_ok==min(32,ok)+ok//1024 and marked_err==min(32,err)+err//1024
    evidence['rungs']['2'][-1].update(k_digests=ok,k_refusals=err,
                                      changed_digests=marked_ok,changed_refusals=marked_err)
    return rows+'\n',ok+err,err


def check_manifest_faults():
    for fault,reason in [('bypass','missing start'),('discard','discarded answer')]:
        for label,args in [('vectors',[]),('sweep',['sweep'])]:
            out=run(2,'reject_'+fault+'_'+label,['./manifest_cases',*args],
                    exits=(8,),CLI_MANIFEST_FAULT=fault)
            assert out.splitlines()[-1]=='manifest witness rejected '+reason
            evidence['rungs']['2'][-1].update(refused=True,reason=reason)


def check_manifest():
    for path in ('manifest_cases.rs','witness.rs','manifest.tsv','manifest_replay.py','manifest_test.in'):
        shutil.copyfile(oracle/path,work/path)
    run(2,'witness_bindings',['python3',oracle/'witness.py'])
    rustc('manifest_cases','manifest_cases','-L','native=.','-l','static=agent_manifest',
          '-l','static=routes','-l','static=web','-l','static=mcp',
          deps=('serde_json','sha2','exact_plan'))
    rows,total,errors=witnessed(run(2,'manifest_answers',['./manifest_cases']))
    assert rows==(oracle/'manifest.tsv').read_text() and rows, 'changed Rust manifest vectors'
    refused=sum(line.split('\t')[-2]=='0' for line in rows.splitlines())
    assert 0<refused==errors<total==len(rows.splitlines())
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()),refusals=refused)
    run(2,'generate_manifests',['python3','manifest_replay.py'])
    replay('agent_manifest')
    check_m5(rows)
    check_manifest_faults()
    run(2,'control_manifest',['./manifest_cases','control'])
    response=run(2,'bypass_manifest',['./manifest_cases','agent_manifest'],exits=(7,))
    assert response.strip()=='mismatch agent_manifest'
    evidence['rungs']['2'][-1]['refused']=True

    for probe in ('skip_commit','replace_commit','replace_tool'):
        refusal=run(2,probe,['./manifest_cases',probe],exits=(7,))
        assert refusal.strip()=='mismatch '+probe
        evidence['rungs']['2'][-1]['refused']=True
    text,total,errors=witnessed(run(2,"generated_manifests",["./manifest_cases","sweep"]))
    match=re.search(r"seed (\w+) manifests (\d+) errors (\d+) sends (\d+)",text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[3])==errors<int(match[2])==total
    evidence["rungs"]["2"][-1].update(seed=match[1],cases=int(match[2]),errors=int(match[3]),sends=int(match[4]))


def main():
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk', repo.parent/'shared/manifest_tools.lsrk',
                 repo.parent/'shared/tool_entry.lsrk', repo.parent/'paths'/'workspace_policy.lsrk',
                 repo.parent/'paths'/'exports.lsrk', *repo.glob('*.lsrk'), *(repo.parent/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path, work/path.name)
    shutil.copyfile(repo.parent/'shared/oracle/wasm.js',work/'wasm.js')
    run(1,'join_analysis',['python3',oracle/'scans.py'])
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    modules=('values','faces','manifest_value','projection','mcp','web',
             'face_read','effects','schema','tool_schema','routes','agent_manifest')
    for module in modules:
        run(1,'verify_'+module,[laser,'verify',module+'.lsrk','--lean'])
        run(1,'build_'+module,[laser,'build',module+'.lsrk','--symbol-prefix','cli_agent_','--release','--lean','--emit-abi','abi',
                               '--static-lib','lib'+module+'.a'])
    if sys.argv[1:]==['bench']:
        from bench import measure
        measure()
        return
    check_faces()
    check_projects()
    check_reader()
    check_effects()
    check_manifest()
    from returned import controls
    controls()
    for module in modules:
        audit(module)

    if not sys.argv[1:]:
        result=subprocess.run(['python3','-u','oracle/check.py','--suites','agent'],cwd=repo.parent)
        report=json.loads((target/'contract-check/suites.json').read_text())
        assert report['integration_groups']==['agent'] and report['compiler_pin']==evidence['compiler_pin']
        evidence['rungs']['3']=report['rungs']['3']
        evidence['suite_driver_exit']=result.returncode
        evidence['suite_failed_steps']=report['failed_steps']
        for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
            if k in report:
                evidence[k]=report[k]
        from recovery import compare
        failures.extend(compare(evidence))
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


if __name__=='__main__':
    if sys.argv[1:]==['bench']:
        main()
    elif os.environ.get('CLI_AGENT_EVIDENCE'):
        # A read-only checkout can keep the complete report in scratch.
        from group_runner import clean, compiler_pin
        try:
            main()
        except Exception as exc:
            failures.append(clean(str(exc)))
            raise
        finally:
            if compiler_pin()!=evidence['compiler_pin']:
                failures.append('pin changed during check')
            evidence['failed_steps']=failures
            Path(os.environ['CLI_AGENT_EVIDENCE']).write_text(json.dumps(evidence,indent=2)+'\n')
            print('failures',failures)
        if failures:
            raise SystemExit(1)
    else:
        finish(main)
