"""Keep one roster of actual command inputs per enabled Rust test."""
from pathlib import Path
import json, re, shutil, subprocess
import turn_cases

oracle = Path(__file__).resolve().parent

def capture(base, phase, binary, cli, env, names):
    root = base/(phase+'-by-case')
    if root.exists():
        shutil.rmtree(root)
    root.mkdir()
    inputs = json.loads((oracle/'inputs.json').read_text())
    index = {tuple(row): i for i,row in enumerate(inputs)}
    matrix = {}
    if phase=='adapter':
        traces=base/'turns'
        if traces.exists():shutil.rmtree(traces)
        traces.mkdir()
    for name in sorted(names):
        dest = root/name
        dest.mkdir()
        case_env=turn_cases.audit(base,name,env) if phase=='adapter' else env
        run = subprocess.run([binary,'--exact',name],cwd=cli,
                             env=dict(case_env,VOCAB_INPUTS=str(dest),VOCAB_ALL_ARGS='1'),
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        result = re.search(r'^test '+re.escape(name)+r' \.\.\. (ok|FAILED)$',run.stdout.decode(errors='replace'),re.M)
        assert result, (name,run.stdout[-500:])
        args = sorted(p.read_bytes().decode().split('\0')[:-1] for p in dest.iterdir())
        matrix[name] = dict(status=result[1], vectors=[index[tuple(a[1:])] for a in args if a[0]=='vocab'],
                            other_commands=[a for a in args if a[0]!='vocab'])
    if phase=='adapter':
        turn_cases.faults(base,binary,cli,dict(env,VOCAB_INPUTS=str(root)))
    (base/(phase+'-matrix.json')).write_text(json.dumps(matrix, indent=2)+'\n')
    return matrix

def expected(names):
    rows = json.loads((oracle/'captured.json').read_text())
    if 'vocab::other_output_errors_still_fail' in names:
        rows.append(['--json'])
    return sorted(rows)

def summarize(base, phase, cases):
    matrix = json.loads((base/(phase+'-matrix.json')).read_text())
    assert {name:r['status'] for name,r in matrix.items()}==cases
    vectors = json.loads((oracle/'inputs.json').read_text())
    rows = sorted(vectors[i] for r in matrix.values() for i in r['vectors'])
    assert rows == expected(cases)
    return matrix
