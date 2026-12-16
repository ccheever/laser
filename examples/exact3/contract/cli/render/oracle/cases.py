"""Run additional integration inputs against the same render graph as the CLI."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

import fixtures

here = Path(__file__).resolve().parent
cli = here.parents[1]
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'contract-check'
stage = work / 'cases'
stage.mkdir(parents=True, exist_ok=True)
os.environ['TMPDIR'] = str(stage)
laser = os.environ['LASER']
report = here.parent / 'evidence.json'
steps = []


def run(name, cmd, cwd=stage, expect=0):
    print(name, flush=True)
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    (stage / (name+'.log')).write_bytes(result.stdout + result.stderr)
    args = [str(a).replace(laser, '$LASER').replace(str(stage), '$CASES').replace(str(cli), '$CLI') for a in cmd]
    step = dict(name=name, command=' '.join(args), exit=result.returncode,
                cwd='$RUST_TREE' if cwd == rust else '$CASES')
    steps.append(step)
    if result.returncode!=expect:
        raise RuntimeError((result.stderr or result.stdout).decode(errors='replace')[-1600:])
    output = result.stdout.decode()
    match = re.search(r'LEAN (\d+)/(\d+)',output+result.stderr.decode(errors='replace'))
    if match:
        step.update(approved=int(match[1]),residual=int(match[2])-int(match[1]))
    return output


def capture():
    src = rust/'contract/cli'
    (stage/'cases.rs').write_text(fixtures.assemble(src))
    shutil.copyfile(here/'commands.rs', stage/'commands.rs')
    os.environ['CARGO_MANIFEST_DIR'] = str(src)
    shutil.copyfile(src/'src/diff.rs', stage/'diff.rs')
    shutil.copyfile(here/'capture.rs', stage/'capture.rs')
    messages = run('cases_build', ['cargo','build','--offline','--locked','--release',
                                   '-p','contract','--bin','contract','--message-format=json'], rust)
    artifacts = [json.loads(line) for line in messages.splitlines() if line.startswith('{')]
    files = [Path(f) for m in artifacts if m.get('reason') == 'compiler-artifact'
             for f in m['filenames'] if f.endswith(('.rlib','.so','.dylib'))]
    args = ['--edition=2024','-O','-C','panic=abort','capture.rs','-o','capture']
    binary, = [a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='contract']
    os.environ['CARGO_BIN_EXE_contract'] = binary
    release = {Path(f) for m in artifacts if m.get("profile",{}).get("opt_level")=="3" for f in m.get("filenames",[])}
    for lib in ('contract_syntax','contract','contract_lower','serde_json'):
        path, = [f for f in files if f in release and re.fullmatch('lib'+lib+r'(-\w+)?\.rlib',f.name)]
        args += ['--extern',lib+'='+str(path)]
    for d in sorted({f.parent for f in files}):
        args += ['-L','dependency='+str(d)]
    (stage/'capture.args').write_text('\n'.join(args)+'\n')
    run('cases_compile', ['rustc','@capture.args'])
    vectors = run('cases_capture', ['./capture']).splitlines()
    assert vectors
    steps[-1]['vectors'] = sum(not s.startswith('case\t') for s in vectors)
    digest = ''.join(hashlib.sha256(row.encode()).hexdigest()+'\n' for row in vectors)
    transcript = here/'cases.sha256'
    if sys.argv[1:] == ['--record']:
        transcript.write_text(digest)
    assert transcript.read_text() == digest, 'integration inputs or oracle results changed'
    return vectors


def literal(field):
    raw = bytes.fromhex(field) if field != '-' else b''
    return 'b"' + ''.join(f'\\x{c:02x}' for c in raw) + '"'


def generate(vectors):
    groups = {}
    cases = {}
    for row in vectors:
        kind, *values = row.split('\t')
        if kind == 'case':
            name, = values
            assert name not in cases
            cases[name] = 0
            continue
        cases[name] += 1
        if kind == 'editor':
            fn = 'cli_fixture_editor'
            labels = ['args','app','row','input','replies','target','status']
            text_count = 5
        elif kind == 'fmt':
            fn = 'cli_fixture_fmt'
            labels = ['args','path','before','after','stdout','saved','valid','status']
            text_count = 6
        else:
            assert kind == 'diff'
            fn = 'cli_fixture_diff'
            labels = ['path','a','b','expected']
            text_count = 4
        assert len(values)==len(labels)
        actual = list(map(literal,values[:text_count])) + values[text_count:]
        args = ','.join(f'{key}: {val}' for key,val in zip(labels,actual))
        module = 'editor' if kind == 'editor' else 'format'
        tests = groups.setdefault(module,{})
        key = 'test_cli_'+kind+'_'+str(len(tests))
        tests[key] = f'pub fn {key}() -> bool:\n\tfacets no_gc, fuel\n\treturn {fn}({args})\n'
    assert cases and all(cases.values())
    steps[-1]['inputs_by_case'] = cases
    steps[-1]['by_kind'] = dict(Counter(s.split('\t')[0] for s in vectors))
    return groups


def execute(module, body, tests):
    entry = module+'_cases.lsrk'
    (stage/entry).write_text(body+'\n'+'\n'.join(tests.values()))
    result = json.loads(run(module+'_replay',[laser,'test',entry,'--pilot-fuel','200000000','--json']))
    assert result['test_report_version']==2 and result['entry_errors']==0
    assert result['ok'] and result['passed']==len(tests) and not result['failed']
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    record, = result['entries']
    assert record['path']==entry and record['status']=='complete'
    assert [(t['name'],t['status']) for t in record['tests']]==[(name,'passed') for name in tests]
    steps[-1].update(passed=result['passed'],arms=result['arms'])
    exports = [arg for test in tests for arg in ('--wasm-export','laser_'+test)]
    output = run(module+'_build',[laser,'build',entry,'--release','--lean','--target=wasm32',
                                  *exports,'-o',module+'.wasm'])
    wasm = run(module+'_wasm',['node',cli/'shared/oracle/wasm.js',module+'.wasm',*tests])
    assert wasm.splitlines() == list(tests)
    steps[-1].update(passed=len(tests),target='wasm32')


def controls(module, body, tests):
    # Compile each fault separately. Command inputs alone include a changed,
    # an unchanged and a missing-newline file, so the large corpus need not
    # be recompiled for every fault.
    probes = ''.join(test for name,test in tests.items() if not name.startswith('test_cli_diff_'))
    for row in (here/'controls.tsv').read_text().splitlines():
        which, label, old, new = row.split('\t')
        if which!=module:
            continue
        assert old in body
        entry = 'fault_'+label+'.lsrk'
        mutated = body.replace(old,new.replace('\\n','\n').replace('\\t','\t'),1)
        (stage/entry).write_text(mutated+'\n'+probes)
        data = json.loads(run('case_reject_'+label,[laser,'test',entry,'--json'],expect=1))
        record, = data['entries']
        assert data['test_report_version']==2 and record['path']==entry
        assert all(t['status'] in ('passed','failed') for t in record['tests'])
        assert [t['name'] for t in record['tests']]==[n for n in tests if not n.startswith('test_cli_diff_')]
        failures = [t['name'] for t in record['tests'] if t['status']=='failed']
        assert data['entry_errors']==0 and not data['ok'] and failures, label
        assert not data['fuel_exhausted'] and data['entries'][0]['status']=='complete'
        steps[-1].update(refused=True,failed_tests=len(failures),example=failures[0])


def replay(vectors):
    for name in ['fields','number','text','shared','diff','excerpt']:
        shutil.copyfile(work/(name+'.lsrk'),stage/(name+'.lsrk'))
    shutil.copyfile(cli/'shared/context.lsrk',stage/'context.lsrk')
    for module,tests in generate(vectors).items():
        body = (here/(module+'.lsrk')).read_text()
        execute(module,body,tests)
        controls(module,body,tests)


if __name__ == '__main__':
    evidence = json.loads(report.read_text())
    try:
        replay(capture())
    except Exception as error:
        evidence['failed_steps'].append('render_cases')
        evidence['case_error'] = str(error).replace(str(stage),'$CASES').replace(str(rust),'$RUST_TREE')
        raise
    finally:
        for step in steps:
            rung = '1' if '--lean' in step['command'] else '2'
            evidence['rungs'][rung].append(step)
        report.write_text(json.dumps(evidence,indent=2)+'\n')
