"""Reproduce the Rust reader transcripts, K replays and negative controls."""
import json
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (evidence, finish, laser, oracle, repo,
                          run, rust, rustc, wasm_replay, work)

from retained import mutations
import account
import runtime
import integration
import base_snapshot

readers=('tokens','keywords','literals','keys','escape','collect')


def replay(name):
    file=name+'_test.lsrk'
    result=json.loads(run(2,'replay_'+name,[laser,'test',file,'--json','--pilot-fuel','200000000']))
    assert result['ok'] and result['failed']==0 and len(result['arms'])==3
    entry,=result['entries']
    assert entry['status']=='complete' and entry['path']==file
    expected=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(', (work/file).read_text())
    assert len(expected)==result['passed']>0
    assert [t['name'] for t in entry['tests'] if t['status']=='passed']==expected
    evidence['rungs']['2'][-1].update(passed=result['passed'], tests=len(expected),arms=result['arms'])


def check_readers():
    for path in ('replay.py','readers.tsv','escape_test.in','literals_test.in','keys_test.in','collect_test.in'):
        shutil.copyfile(oracle/path,work/path)
    run(2,'prepare_readers',['python3',oracle/'prepare.py'])
    args=['rustc','--edition=2024','-O','reader_cases.rs']
    run(2,'compile_reader_vectors',[*args,'-o','reader_vectors'])
    rows=run(2,'reader_answers',['./reader_vectors'])
    assert rows==(oracle/'readers.tsv').read_text() and rows, 'changed Rust reader answers'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_readers',['python3','replay.py'])
    for name in ('literals','keys','escape','collect'):
        replay(name)
        wasm_replay('wasm_'+name, (name,))
    run(2,'compile_reader_sweep',[*args,'-o','reader_sweep','--cfg','sweep','-Lnative=.',
        '-lstatic=literals','-lstatic=keys','-lstatic=escape','-lstatic=collect'])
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


applications=('files','metadata','uses','kept','warnings','schedule','publish_warnings','walk_statements')


def check_app():
    for path in ('app_replay.py','apps.tsv',*(m+'_test.in' for m in applications)):
        shutil.copyfile(oracle/path,work/path)
    run(2,'prepare_apps',['python3',oracle/'app.py'])
    libs=['-lstatic='+s for s in ('literals','escape','keys','collect',*applications)]
    deps=('exact_plan_analysis','exact_data_seam','contract_types','contract_syntax','contract_lower','serde_json')
    rustc('app_cases','app_cases','-Lnative=.',*libs,deps=deps)
    capacity=run(2,'loan_bounds',['./app_cases','capacities'])
    comparisons=int(re.fullmatch(r'capacity comparisons (\d+)',capacity.strip())[1])
    assert comparisons>0
    evidence['rungs']['2'][-1].update(comparisons=comparisons)
    # Isolate the same sizing helper so each build can set the two flags
    # independently without rebuilding the CLI and its dependencies.
    source=(oracle/'adapter/grants.rs').read_text()
    helper=source[source.index('fn loan('):source.index('\n}',source.index('fn loan('))+2]
    cases=(oracle/'app_cases.rs').read_text()
    test=cases[cases.index('fn capacities()'):cases.index('\n}',cases.index('fn capacities()'))+2]
    (work/'loan_test.rs').write_text(helper+'\n'+test.replace('fn capacities()', 'fn main()').replace('ported::capacity(', 'loan('))
    for checks,debug in (('yes','no'),('no','yes')):
        run(2,'compile_loan_'+checks,['rustc','--edition=2024','-O','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,'loan_test.rs'])
        assert run(2,'overflow_'+checks,['./loan_test'])==capacity
        evidence['rungs']['2'][-1].update(comparisons=comparisons)
    runtime.check(libs, deps)
    rows=run(2,'app_answers',['./app_cases','vectors'])
    assert rows==(oracle/'apps.tsv').read_text() and rows, 'changed Rust grant answers'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_app',['python3','app_replay.py'])
    shutil.copyfile(work/'walk_statements_test.in',work/'walk_statements_test.lsrk')
    for name in applications:
        replay(name)
    for name in applications[:-2]:
        wasm_replay('wasm_'+name, (name,))
    wasm_replay('publish_test', ('walk_statements','publish_warnings'))
    run(2,'control_apps',['./app_cases','control'])
    for name in ('check','source_use','kept_names'):
        response=run(2,'bypass_'+name,['./app_cases',name],exits=(7,))
        assert response.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    for name in ('skip_path','replace_path','skip_order','replace_order'):
        response=run(2,name,['./app_cases',name],exits=(7,))
        assert response.strip()=='mismatch sources'
        evidence['rungs']['2'][-1]['refused']=True
    for name in ('skip_collect','replace_collect'):
        response=run(2,name,['./app_cases',name],exits=(7,))
        assert response.strip()=='mismatch kept_names'
        evidence['rungs']['2'][-1]['refused']=True
    for name in ('skip_publication','replace_publication'):
        response=run(2,name,['./app_cases',name],exits=(7,))
        assert response.strip()=='mismatch check'
        evidence['rungs']['2'][-1]['refused']=True
    for name in ('skip_walk','replace_walk'):
        response=run(2,name,['./app_cases',name],exits=(7,))
        assert response.strip()=='mismatch nested'
        evidence['rungs']['2'][-1]['refused']=True
    text=run(2,'app_filesystem',['./app_cases'])
    m=re.search(r'filesystem comparisons (\d+) warnings (\d+)',text)
    assert m and int(m[1])>0 and int(m[2])>0
    evidence['rungs']['2'][-1].update(comparisons=int(m[1]),warnings=int(m[2]))
    text=run(2,'generated_apps',['./app_cases','generated'])
    m=re.search(r'seed (\w+) applications (\d+) dependencies (\d+) lists (\d+) invalid (\d+) imports (\d+) kept (\d+)',text)
    assert m and int(m[2])>=1_000_000 and all(0<int(n)<int(m[2]) for n in m.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=m[1],per_reader=int(m[2]),dependencies=int(m[3]),
        lists=int(m[4]),invalid_utf8=int(m[5]),imports=int(m[6]),kept=int(m[7]))
    text=run(2,'generated_entries',['./app_cases','entries'])
    m=re.search(r'seed (\w+) entries (\d+) skipped (\d+) directories (\d+) sources (\d+) invalid (\d+) appended (\d+)',text)
    assert m and int(m[2])>=1_000_000 and all(int(n)>0 for n in m.groups()[2:])
    assert sum(map(int,m.groups()[2:5]))==int(m[2]) and int(m[7])>=int(m[2])
    evidence['rungs']['2'][-1].update(seed=m[1],per_entry=int(m[2]),skipped=int(m[3]),
        directories=int(m[4]),sources=int(m[5]),invalid_utf8=int(m[6]),appended=int(m[7]))


def main():
    evidence["base"] = base_snapshot.check()
    compiler=run(1,'compiler',[laser,'--version']).strip()
    assert 'git='+evidence['compiler_pin'] in compiler
    evidence['compiler_version']=compiler
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk', repo.parent/'shared/diagnostics.lsrk', *repo.glob('*.lsrk'),
                 *(repo.parent/'vendor/base').glob('*.lsrk'), repo.parent/'paths/workspace_policy.lsrk',
                 repo.parent/'paths/exports.lsrk',repo.parent/'agent/face_read.lsrk']:
        shutil.copyfile(path,work/path.name)
    run(1,'join_grants',['python3',oracle/'deps.py'])
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--bin','contract',
                   '--message-format=json'],cwd=rust)
    for name in readers+applications:
        run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
        run(1,'build_'+name,[laser,'build',name+'.lsrk','--symbol-prefix','cli_grants_',
            '--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'])
    check_readers()
    check_app()
    calls=account.check(replay)
    mutations(readers+applications)
    if not sys.argv[1:]:
        integration.integrate()
        account.compare_adapter(calls)
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


finish(main)
