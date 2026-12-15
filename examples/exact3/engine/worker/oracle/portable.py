import os
from pathlib import Path
import re
import tempfile

import pack
import verify


def tests(full):
    sequence = pack.load()
    prefix = verify.source() + Path('oracle/replay.lsrk').read_text()
    if full:
        cases = list(pack.complete(sequence))
        return prefix + ''.join(code for _, code in cases), sum(n for n, _ in cases)
    code, steps = pack.portable(sequence)
    prefix += Path('oracle/private.lsrk').read_text()
    for row in Path('oracle/capacity.tsv').read_text().splitlines():
        n, outcome, *fix = row.split('\t')
        code += f'pub fn test_capacity_{n}() -> bool:\n\treturn ew_capacity({n})=={str(outcome=="ok").lower()}\n'
        if fix:
            code += f'''pub fn test_capacity_remedy() -> bool:
\tfacets no_gc, fuel
\tvar msg: FixedArray[u8,32]=fixed_new()
\tif ew_invalid_capacity(edit message: msg.as_mut_slice().take_mut(31))!=0: return false
\tif ew_invalid_capacity(edit message: msg.as_mut_slice())!=32: return false
\treturn msg.as_slice().eq_at(0,b"{fix[0]}")
'''
    return prefix + code, steps


def replay(work, laser, run, full=False, wasm=True):
    source, steps = tests(full)
    program = work / ('long.lsrk' if full else 'cases.lsrk')
    program.write_text(source)
    result = run(laser, 'test', program, '--target=native64')
    print(result, flush=True)
    n = int(re.search(r'(\d+)/\d+ passed', result)[1])
    assert n == source.count('pub fn test_') and n>0
    if wasm:
        target = program.with_suffix('.wasm')
        print(run(laser, 'build', program, '--target=wasm32', '--release', '--lean',
                  '--wasm-ld-arg', '-zstack-size=1048576', '-o', target).splitlines()[0])
        report = run('node', 'oracle/wasm.js', target)
        print(report)
        assert int(report.split()[0]) == n
    return dict(three_arm=n, wasm=n if wasm else None, steps=steps)


if __name__ == '__main__':
    import subprocess
    def run(*args):
        result=subprocess.run(args,text=True,stdout=subprocess.PIPE)
        if result.returncode:
            print(result.stdout,flush=True)
            result.check_returncode()
        return result.stdout

    with tempfile.TemporaryDirectory() as tmp:
        # A mutation may fail fast on the short suite. To survive it must
        # also match every committed transition in a fresh native build.
        replay(Path(tmp),os.environ['LASER'],run,wasm=False)
        verify.native(Path(tmp),os.environ['LASER'],run)
