"""Run additional integration inputs against the same render graph as the CLI."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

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


def run(name, cmd, cwd=stage):
    print(name, flush=True)
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    (stage / (name+'.log')).write_bytes(result.stdout + result.stderr)
    args = [str(a).replace(laser, '$LASER').replace(str(stage), '$CASES') for a in cmd]
    step = dict(name=name, command=' '.join(args), exit=result.returncode,
                cwd='$RUST_TREE' if cwd == rust else '$CASES')
    steps.append(step)
    if result.returncode:
        raise RuntimeError((result.stderr or result.stdout).decode(errors='replace')[-1600:])
    return result.stdout.decode()


def capture():
    src = rust/'contract/cli'
    fmt = (src/'tests/it/fmt.rs').read_text()
    original, = re.findall(r'let original = (".*");', fmt)
    (stage/'cases.rs').write_text(f'const EOF_INPUT: &str = {original};\n')
    shutil.copyfile(src/'src/diff.rs', stage/'diff.rs')
    shutil.copyfile(here/'capture.rs', stage/'capture.rs')
    messages = run('cases_build', ['cargo','build','--offline','--locked','--release',
                                   '-p','contract','--lib','--message-format=json'], rust)
    artifacts = [json.loads(line) for line in messages.splitlines() if line.startswith('{')]
    files = [Path(f) for m in artifacts if m.get('reason') == 'compiler-artifact'
             for f in m['filenames'] if f.endswith(('.rlib','.so','.dylib'))]
    args = ['--edition=2024','-O','-C','panic=abort','capture.rs','-o','capture']
    for lib in ('contract_syntax',):
        path, = [f for f in files if re.fullmatch('lib'+lib+r'(-\w+)?\.rlib',f.name)]
        args += ['--extern',lib+'='+str(path)]
    for d in sorted({f.parent for f in files}):
        args += ['-L','dependency='+str(d)]
    (stage/'capture.args').write_text('\n'.join(args)+'\n')
    run('cases_compile', ['rustc','@capture.args'])
    vectors = run('cases_capture', ['./capture']).splitlines()
    assert vectors
    steps[-1]['vectors'] = len(vectors)
    digest = ''.join(hashlib.sha256(row.encode()).hexdigest()+'\n' for row in vectors)
    transcript = here/'cases.sha256'
    if sys.argv[1:] == ['--record']:
        transcript.write_text(digest)
    assert transcript.read_text() == digest, 'integration inputs or oracle results changed'
    return vectors


def literal(field):
    raw = bytes.fromhex(field) if field != '-' else b''
    return 'b"' + ''.join(f'\\x{c:02x}' for c in raw) + '"'


def replay(vectors):
    for name in ['fields','number','text','shared','diff']:
        shutil.copyfile(work/(name+'.lsrk'),stage/(name+'.lsrk'))
    code = (cli/'oracle/diff.lsrk').read_text().split('pub fn test_cli_diff_retry')[0]
    code = code.replace('cli_unified, cli_diff_size', 'cli_unified')
    for index,row in enumerate(vectors):
        kind, *values = row.split('\t')
        assert kind == 'diff'
        path, a, b, expected = map(literal,values)
        code += f'pub fn test_cli_format_{index}() -> bool:\n\tfacets no_gc, fuel\n'
        code += f'\treturn cli_diff_replay(path: {path}, a: {a}, b: {b}, expected: {expected})\n'
    (stage/'cases.lsrk').write_text(code)
    result = json.loads(run('cases_replay',[laser,'test','cases.lsrk','--json']))
    assert result['ok'] and result['passed']==len(vectors)
    assert [e['status'] for e in result['entries']]==['complete']
    steps[-1]['passed'] = result['passed']


if __name__ == '__main__':
    evidence = json.loads(report.read_text())
    try:
        replay(capture())
    except Exception as error:
        evidence['failed_steps'].append('render_cases')
        evidence['case_error'] = str(error).replace(str(stage),'$CASES').replace(str(rust),'$RUST_TREE')
        raise
    finally:
        evidence['rungs']['2'].extend(steps)
        report.write_text(json.dumps(evidence,indent=2)+'\n')
