"""Exercise the changed K with the committed vectors, using a smaller Wasm link."""
import os
from pathlib import Path
import re
import hashlib
import json
import sys
import subprocess

from replay import tests


def definitions(src, names):
    return [re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*', src)[0]
            for name in names]


def closure(program):
    files = [('types',['WebSpan','WebDiagnostic','WebCensusEmission','WebRequest','WebCompletion','WebProgress']), ('text',['base_scalar','base_validate','base_compare','base_find']),
             ('number',['base_digits','base_integer'])]
    parts = []
    for stem,names in files:
        src = Path('../types.lsrk') if stem == 'types' else next(Path('vendor/base').glob('*/'+stem+'.lsrk'))
        parts.extend(definitions(src.read_text(),names))
    if 'web_plan_baked_path(' in program:
        from stage import facts_path
        parts.append(facts_path())
    if 'web_records_path(' in program:
        from stage import records_source, records_roots
        parts.append(records_source(records_roots(program),False))
    program = program.split('// Thin bridge for the Exact3 diagnostic crate.')[0]
    return '\n'.join(parts)+'\n'+re.sub(r'^from .+? import .+$','',program,flags=re.M)


def blocks(src):
    # Resolve direct callees, record names and constants from the original
    # test graph. Use the mutant bodies only when emitting the selected unit.
    return {m[1]:m[0] for m in re.finditer(
        r'(?m)^(?:pub )?(?:fn|record|const) (\w+)[^\n]*(?:\n\t[^\n]*)*',src)}


def subset(source, inputs, name, changed):
    combined=closure(source)+'\n'+inputs
    table=blocks(combined)
    original=blocks(Path(name).read_text())
    mutated=blocks(changed)
    assert original.keys()==mutated.keys()
    edited={n for n in original if original[n]!=mutated[n]} or set(original)
    calls={n:set(re.findall(r'\b\w+\b',body)) & table.keys() for n,body in table.items()}
    def reachable(names):
        seen=set()
        pending=set(names)
        while pending:
            n=pending.pop()
            seen.add(n)
            pending.update(calls[n]-seen)
        return seen
    roots=[n for n in table if n.startswith('test_web_') and reachable([n]) & edited]
    assert roots,edited
    wanted=reachable(roots)
    return '\n'.join(mutated.get(n,body) for n,body in table.items() if n in wanted)+'\n'


if __name__ == '__main__':
    root = Path.cwd()
    os.chdir(Path(__file__).resolve().parents[1])
    src = root/'trial.lsrk'
    inputs = tests()
    files = os.environ['WEB_FILES'].split()
    focus = os.environ.get('WEB_FILE')
    if focus:
        source='\n'.join((Path(name) if name==focus else root/name).read_text() for name in files)
        text=subset(source,inputs,focus,(root/focus).read_text())
    else:
        text=closure('\n'.join((root/name).read_text() for name in files))+'\n'+inputs
    # Cache only an executed trial with exactly this mutant, reached tests,
    # embedded vectors, dependency bodies, vendored bytes and toolchain.
    key=hashlib.sha256(os.environ['K_PIN'].encode())
    for path in [Path('oracle/mutate.py'),Path('oracle/wasm.mjs'),*sorted(Path('vendor').rglob('*.lsrk'))]:
        key.update(path.read_bytes())
    if focus:
        key.update((root/focus).read_bytes())
    key.update(text.encode())
    cache=Path(os.environ['WEB_TRIALS']) if 'WEB_TRIALS' in os.environ else None
    result=cache/key.hexdigest() if cache else None
    if result and result.exists():
        sys.exit(int(result.read_text()))
    src.write_text(text)
    wasm = root/'trial.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--dev','--target=wasm32','--lean','-o',wasm],check=True)
    try:
        trial=subprocess.run(['node','oracle/wasm.mjs',wasm,str(text.count('pub fn test_web_'))],
                             timeout=60,capture_output=True,text=True)
    except subprocess.TimeoutExpired:
        print('mutation exceeded the Wasm deadline',file=sys.stderr)
        sys.exit(1)
    if trial.returncode and 'AssertionError' not in trial.stderr and 'RuntimeError' not in trial.stderr:
        raise RuntimeError(trial.stderr)
    if result:
        tmp=result.with_suffix('.'+str(os.getpid()))
        tmp.write_text(str(trial.returncode))
        tmp.replace(result)
    print(trial.stderr if trial.returncode else trial.stdout)
    sys.exit(trial.returncode)
