"""Stage the group in scratch and compare with the pinned Rust compiler."""
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

here = Path.cwd()
oracle = here / 'oracle'
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
cli = rust / 'contract/cli'
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'cli-targets'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
version = subprocess.check_output([laser, '--version'], text=True).strip()
pin = re.search(r'git=(\w+)', version)[1]
assert pin == env.get('K_PIN', pin)
evidence = dict(exact3_pin=env.get('EXACT3_PIN') or subprocess.check_output(
    ['git', 'rev-parse', 'HEAD'], cwd=rust, text=True).strip(),
    compiler_pin=pin, host=platform.platform(),
    rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
    rungs={'1': [], '2': [], '3': []})
log = here / 'evidence.json'


def clean(s):
    for path, key in [(laser, 'LASER'), (here, 'GROUP'), (rust, 'RUST_TREE'), (work, 'WORK'), (env['CARGO_TARGET_DIR'], 'CARGO_TARGET_DIR'), (work.parent, 'CARGO_TARGET_DIR')]:
        s = s.replace(str(path), '$'+key)
    return s


def run(rung, name, args, cwd=work, negative=False):
    print(name, flush=True)
    result = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / (name+'.log')).write_bytes(result.stdout)
    output = result.stdout.decode(errors='replace')
    item = dict(command=clean(shlex.join(map(str, args))), cwd=clean(str(cwd)),
                name=name, exit=result.returncode)
    if m := re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|passed \(Native)', output):
        if 'CheckIr sites approved' in m[0]:
            item.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
        else:
            item.update(passed=int(m[1]), total=int(m[2]))
    if m := re.search(r'LEAN (\d+)/(\d+)', output):
        item.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    ok = result.returncode == 0
    if negative:
        ok = not ok and 'FAIL test_cli_' in output and 'total' in item
        item['refused'] = ok
    if not ok:
        item['error'] = clean(output[-1800:])
    evidence['rungs'][str(rung)].append(item)
    log.write_text(json.dumps(evidence, indent=2)+'\n')
    if not ok:
        raise SystemExit(item['error'])
    return output


def reference():
    metadata = run(2, 'reference', ['cargo', 'build', '--offline', '--locked', '--release',
                   '-p', 'contract', '--lib', '--message-format=json'], rust)
    libraries = {}
    directories = set()
    for line in metadata.splitlines():
        if line.startswith('{'):
            event = json.loads(line)
            for path in event.get('filenames', []):
                directories.add(Path(path).parent)
                if path.endswith('.rlib'):
                    libraries[event['target']['name']] = Path(path)
    paths = sorted(directories)
    run(2, 'link', ['rustc', '--edition=2024', '-O', '-Cpanic=abort', '-Clto=thin', '-Ccodegen-units=2',
                    oracle/'answers.rs', '--extern', 'contract='+str(libraries['contract']),
                    *['-Ldependency='+str(p) for p in paths], '-o', 'answers'])
    names = set()
    for test in ('local', 'providers'):
        names.update(re.findall(r'"([^"\s]*\.plan)"', (cli/f'tests/preflight/{test}.rs').read_text()))
    return run(2, 'answers', ['./answers', *sorted(names)])


def literal(b):
    return 'b"'+''.join('\\x%02x' % byte for byte in b)+'"'


def replay(vectors):
    src = (oracle/'replay.lsrk').read_text()
    names = []
    for i, line in enumerate(vectors.splitlines()):
        kind, *args = line.split('\t')
        a, b = [literal(bytes.fromhex(x)) for x in args]
        name = f'test_cli_targets_{kind}_{i}'
        names.append(name)
        src += f'\n@export_abi\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n'
        src += f'\treturn cli_test_path(src: {a},expected: {b})\n'
    assert names
    return src, names


def main():
    source = (here/'module_targets.lsrk').read_text()
    (work/'targets.lsrk').write_text(source)
    run(1, 'lean', [laser, 'build', 'targets.lsrk', '--release', '--lean', '--emit-abi',
                     'abi', '--static-lib', 'libtargets.a'])
    vectors = reference()
    saved = oracle/'vectors.tsv'
    if sys.argv[1:] == ['harvest']:
        saved.write_text(vectors)
    assert saved.read_text() == vectors
    tests, names = replay(vectors)
    evidence['vectors'] = len(names)
    (work/'cases.lsrk').write_text(source+tests)
    run(2, 'replay', [laser, 'test', 'cases.lsrk'])
    assert evidence['rungs']['2'][-1]['passed'] == len(names)
    run(1, 'wasm', [laser, 'build', 'cases.lsrk', '--release', '--lean', '--target=wasm32',
                    *[a for n in names for a in ('--wasm-export', 'laser_'+n)], '-o', 'cases.wasm'])
    run(2, 'wasm_replay', ['node', oracle/'wasm.js', 'cases.wasm', *names])
    (work/'bad.lsrk').write_text(source.replace('.admission.json', '.admissioX.json')+tests)
    run(2, 'suffix', [laser, 'test', 'bad.lsrk'], negative=True)


if __name__ == '__main__':
    main()
