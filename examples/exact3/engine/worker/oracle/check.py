import json
import pack, verify
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
tree = work / 'workspace'
worker = tree / 'engine/worker'
laser = env['LASER']
commands = []


def run(*args, cwd=None):
    cmd = [str(x) for x in args]
    commands.append(' '.join(cmd).replace(laser, '$LASER').replace(str(work), '$BUILD'))
    print(commands[-1], flush=True)
    return subprocess.check_output(cmd, cwd=cwd, text=True)


def stock():
    rust = Path(env['RUST_TREE']).resolve()
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    shutil.copy2(rust / 'engine/worker/src/lib.rs', worker / 'src')
    tests = (worker / 'src/tests.rs').read_text()
    examples = worker / 'examples'
    examples.mkdir(exist_ok=True)
    (examples / 'probe.inc').write_text(tests[tests.index('struct Probe'):tests.index('struct Harness')])
    shutil.copy2('oracle/capacity.rs', examples)
    capacities = sorted(set(map(int, re.findall(r'(?:harness|::start)\(\s*(\d+),', tests))) | {0, 1, 2**32, 2**64-1})
    answers = run('cargo', 'run', '--offline', '--locked', '-p', 'exact-engine-worker',
                  '--example', 'capacity', '--', *capacities, cwd=tree)
    assert answers == Path('oracle/capacity.tsv').read_text()


def replay():
    source = verify.source() + Path('oracle/replay.lsrk').read_text()
    cases, steps = pack.portable(pack.load())
    source += cases
    tests = []
    for row in Path('oracle/capacity.tsv').read_text().splitlines():
        n, result, *_ = row.split('\t')
        tests.append(f'pub fn test_capacity_{n}() -> bool:\n\treturn ew_capacity({n})=={str(result=="ok").lower()}\n')
    program = work / 'replay.lsrk'
    program.write_text(source + '\n'.join(tests))
    result = run(laser, 'test', program, '--target=native64')
    print(result)
    return dict(capacities=len(tests), traces=cases.count('pub fn test_'), steps=steps)


if __name__ == '__main__':
    if 'replay' in sys.argv:
        replay()
        sys.exit()
    stock()
    sites = verify.verify(work,laser,run)
    total = verify.native(work,laser,run)
    count = replay()
    evidence = dict(exact3=env['EXACT3_PIN'], compiler=env['K_PIN'], rustc=run('rustc', '--version').strip(),
                    host=platform.platform(), commands=commands, portable=count, native_steps=total, lean=sites)
    Path('evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
