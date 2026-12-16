"""Keep the shared section runner's output in a disposable checkout."""
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'oracle'))
from groups import fragment, members, here, scratch
from seams import verify
from ink import prefix

laser = os.environ['LASER']


def identity():
    version = subprocess.check_output([laser, '--version'], text=True).strip()
    commit = re.search(r'\bgit=([0-9a-f]{40})\b', version)
    if not commit or commit[1] != os.environ['K_PIN']:
        raise RuntimeError('Laser binary differs from K_PIN: ' + version)
    print(version, flush=True)
    return version


def build():
    """Compile all portable and native implementation files without workspace.py."""
    commands = []
    def run(*args):
        commands.append(' '.join(args).replace(laser, '$LASER'))
        print(commands[-1], flush=True)
        return subprocess.check_output(args, cwd=scratch, text=True)
    report = dict(laser=identity(), commands=commands)
    plan = runpy.run_path(str(root / 'oracle/stage.py'))
    support = [here / p for p in plan['support']]
    extra = ('prepared_refs paint_state shape_wait placements levels columns '
             'safety runs breaks discretionary alignment_map').split()
    paths = support + [here / 'shared' / (s+'.lsrk') for s in extra] + members('paint', native=True)
    (scratch / 'session.lsrk').write_text('\n'.join(map(fragment, paths)))
    for target, output in [('native64', ['--emit-abi', 'api']), ('wasm32', ['-o', 'paint.wasm'])]:
        report[target] = verify(run, laser, 'session.lsrk', target)
        run(laser, 'build', 'session.lsrk', '--lean', '--release', '--target='+target, *output)
    (scratch / 'te_ink.lsrk').write_text(prefix()+'\n'+fragment(root / 'ink.lsrk'))
    data = json.loads(run(laser, 'build', 'te_ink.lsrk', '--owner', 'TeInkBank', '--lean',
                          '--release', '--emit-abi', 'te_ink', '--static-lib', 'libte_ink.a', '--json'))
    assert data['verification_mode'] == 'lean4'
    proof = data['lean_ir']
    report['owner'] = dict(approved=proof['approved'], residual=proof['total']-proof['approved'])
    (scratch / 'build.json').write_text(json.dumps(report, indent=2)+'\n')
    print(report)


def full():
    output = scratch / 'evidence.json'
    output.write_text('{"ok":false}\n')
    version = identity()
    with tempfile.TemporaryDirectory(dir=scratch) as stage:
        exact = Path(stage) / 'examples/exact3'
        engine = exact / 'text/engine'
        # Skip output trees even when a caller puts its target inside the group.
        def ignore(folder, names):
            return [n for n in names if n in ('__pycache__', 'target') or
                    (Path(folder)/n).resolve() == scratch.resolve()]
        shutil.copytree(here, engine, ignore=ignore)
        snapshot = Path(os.environ.get('ENGINE_BASE_SNAPSHOTS', here.parents[1] / 'base/snapshot'))
        shutil.copytree(snapshot, exact / 'base/snapshot', ignore=ignore)
        work = engine / 'paint'
        for cmd in [['../oracle/section.py', 'paint'], ['oracle/sweep.py', 'verify'], ['oracle/finish.py']]:
            subprocess.run([sys.executable, *cmd], cwd=work, check=True)
        report = json.loads((work / 'evidence.json').read_text())
        assert report['ok'] and report['compiler_pin'] == os.environ['K_PIN']
        report['laser_version'] = version
        report['identity_command'] = '$LASER --version'
        output.write_text(json.dumps(report, indent=2)+'\n')
        # The lead stages a private group copy and removes its evidence first.
        # Never replace an existing file in the caller's checkout.
        if os.environ.get('ENGINE_SCRATCH') and not (root / 'evidence.json').exists():
            with (root / 'evidence.json').open('xb') as dest:
                dest.write(output.read_bytes())
    print('evidence', output)


if __name__ == '__main__':
    if sys.argv[1] == 'build':
        build()
    else:
        full()
