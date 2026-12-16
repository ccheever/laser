"""Replay committed vectors in kmutate's working copy."""
from pathlib import Path
import os
import subprocess
import tempfile


def canonical(text):
    return text.expandtabs(2).strip() + '\n'


def join():
    paths = Path('oracle/order').read_text().splitlines()
    return '\n'.join(canonical(Path(p).read_text().removeprefix('from "fields.lsrk" import base_Decimal, base_Width\n')) for p in paths)


def tests():
    extra = Path('oracle/limits.lsrk')
    return Path('oracle/vectors.txt').read_text() + ('\n' + canonical(extra.read_text()) if extra.exists() else '')


def focused(program, group):
    """Only the file's tests and their transitive definitions for kmutate --fast."""
    import re
    names = {'parts': ('parts_',), 'store': ('keep','open','fail','index','manifest','empty_positional',
             'capacity','exact_capacity','short_loans','stale','duplicate','identity_first','token_limit','rollover'), 'visitor': ('serde_', 'parts_schema', 'view_change', 'rollover', 'frame_selection')}
    starts = tuple('test_doc_' + prefix for prefix in names[group])
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+)')
    matches = list(decl.finditer(program))
    table = {m[1]: program[m.start():matches[i+1].start() if i+1<len(matches) else None]
             for i,m in enumerate(matches)}
    assert len(table) == len(matches)
    needed = {key for key in table if key.startswith(starts)}
    pending = list(needed)
    while pending:
        for name in re.findall(r'\b\w+\b',table[pending.pop()]):
            if name in table and name not in needed:
                needed.add(name)
                pending.append(name)
    return '\n'.join(body for name,body in table.items() if name in needed)


if __name__ == '__main__':
    import sys
    program = join() + '\n' + tests()
    if len(sys.argv)>1:
        program = focused(program, sys.argv[1])
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
    target.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        src = Path(tmp) / 'trial.lsrk'
        wasm = src.with_suffix('.wasm')
        src.write_text(program)
        subprocess.run([os.environ['LASER'], 'build', src, '--dev', '--lean',
                        '--target=wasm32', '-o', wasm], check=True, timeout=120, cwd=tmp)
        output = subprocess.check_output(['node', 'oracle/wasm.js', wasm], text=True, timeout=20)
        assert int(output.split()[-1]) == program.count('pub fn test_')
