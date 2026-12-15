"""Replay committed answers, independently re-harvest them, and check the ABI."""
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
oracle = root / 'oracle'
env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(prefix='run_', dir=env['TMPDIR']))
tree = Path(env.get('RUST_TREE', '.')).resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else 'all'
report = dict(host=platform.platform(), compiler=env.get('K_PIN') or env['LASER_PIN'],
              exact3=env['EXACT3_PIN'], commands=[])


def run(*args, cwd=work, reject=False):
    args = list(map(str, args))
    proc = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    cmd = ' '.join(args).replace(str(work), '$WORK').replace(str(root), '.').replace(laser, '$LASER')
    report['commands'].append(dict(cmd=cmd, exit=proc.returncode))
    if bool(proc.returncode) != reject:
        print(proc.stdout[-3000:], proc.stderr[-3000:], file=sys.stderr)
        raise RuntimeError(cmd)
    return proc.stdout


def link(source, binary, *extra):
    raw = run('cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-cli',
              '--lib', '--message-format=json', cwd=tree)
    libs = {}
    paths = set()
    for a in map(json.loads, raw.splitlines()):
        if a['reason'] == 'compiler-artifact':
            for name in a['filenames']:
                if name.endswith(('.rlib', '.so', '.dylib')):
                    paths.add(Path(name).parent)
                    libs[a['target']['name']] = name
    flags = ['--edition=2021', '-O', '-Cpanic=abort']
    for path in sorted(paths):
        flags.extend(['-L', str(path)])
    flags += ['--extern', 'exact_cli=' + libs['exact_cli']]
    (work / 'flags').write_text('\n'.join(flags) + '\n')
    run('rustc', oracle / source, '@flags', *extra, '-o', binary)


def harvest():
    assert (tree / 'cli/Cargo.toml').is_file(), 'set RUST_TREE to the Exact3 pin'
    report['rustc'] = run('rustc', '--version').strip()
    link('harvest.rs', 'harvest')
    run(work / 'harvest')
    for name in ['words.tsv']:
        if mode == 'capture' and not (oracle / name).exists():
            shutil.copyfile(work / name, oracle / name)
        assert (work / name).read_bytes() == (oracle / name).read_bytes(), name


def word_tests():
    checks = (oracle / 'word_test.lsrk').read_text()
    words = (oracle / 'words.tsv').read_text().splitlines()
    for i, row in enumerate(words + ['0\t3\t', '1\t4\t', '2\t2\t', '3\t2\t', '4\t0\t']):
        f, t, word = row.split('\t')
        checks += f'pub fn test_xcli_word_{i}() -> bool:\n'
        checks += f'\treturn xcli_check_word(family: {f}, tag: {t}, expected: b"{word}")\n'
    return checks


def replay(body, tests, reject=False):
    (work / 'replay.lsrk').write_text(body + '\n' + tests)
    out = json.loads(run(laser, 'test', 'replay.lsrk', '--json', reject=reject))
    assert set(out['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'} and not out['fuel_exhausted']
    if reject:
        assert out['failed'] and not out['ok']
    else:
        assert out['ok'] and out['passed'] and not out['failed']
    return out


def build(body):
    (work / 'manual.lsrk').write_text(body)
    b = json.loads(run(laser, 'build', 'manual.lsrk', '--release', '--lean', '--emit-abi',
                       'abi', '--static-lib', 'libmanual.a', '--json'))
    assert b['ok'] and b['verification_mode'] == 'lean4'
    report['lean'] = dict(approved=b['lean_approved'], residual=b['portable_k']['residual_sites'],
                          ir=b['ir_hash'])


def main():
    src = (root / 'manual/words.lsrk').read_text()
    if mode not in ('k', 'replay'):
        harvest()
    tests = word_tests()
    if mode == 'replay':
        replay(src, tests)
        return
    build(src)
    report['tests'] = replay(src, tests)
    if mode == 'k':
        return
    report['mutations'] = []
    for family, tag, word in (row.split('\t') for row in (oracle / 'words.tsv').read_text().splitlines()):
        old = 'text: b"' + word + '"'
        assert src.count(old) == 1
        replay(src.replace(old, 'text: b"?"'), tests, True)
        report['mutations'].append(word)
    (root / 'evidence.json').write_text(json.dumps(report, indent=2) + '\n')
    print(report['lean'], report['tests'], 'refused', len(report['mutations']))


if __name__ == '__main__':
    main()
    shutil.rmtree(work)
