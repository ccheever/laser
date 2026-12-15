"""Install render adapters on a fresh copy. Leave the pinned tree intact."""
from pathlib import Path
import hashlib
import os
import shutil
import subprocess
import sys

work = Path.cwd()
tree = work / 'tree'
source = Path(os.environ['RUST_TREE']).resolve()
adapters = Path(__file__).resolve().parent
modules = ('excerpt', 'cap', 'diff')


def stock():
    # Build a local index for tests using git ls-files on archive checkouts.
    if tree.exists():
        if not (tree / '.cli-scratch-copy').exists():
            raise SystemExit('existing directory is not this harness’s scratch tree')
        if (tree / 'target').is_dir():
            (tree / 'target').rename(work / 'test-target')
        shutil.rmtree(tree)
    shutil.copytree(source, tree, symlinks=True,
                    ignore=lambda p, files: ['.git', 'target'] if Path(p) == source else [])
    subprocess.run(['git', 'init', '-q'], cwd=tree, check=True)
    subprocess.run(['git', 'add', '-f', '.'], cwd=tree, check=True)
    (tree / '.cli-scratch-copy').touch()
    if (work / 'test-target').exists():
        (work / 'test-target').rename(tree / 'target')
    # Restoring reference files with old mtimes can reuse an adapted build.
    for module in ('excerpt.rs', 'diff.rs'):
        (tree / 'contract/cli/src' / module).touch()


def install():
    shutil.copyfile(adapters / 'link.rs', work / 'link.rs')
    args = ['rustc', '--edition=2024', '--crate-name', 'cli_k', '--crate-type', 'rlib',
            '-O', str(work / 'link.rs'), '-L', 'native='+str(work),
            '-o', str(work / 'libcli_k.rlib')]
    for module in modules:
        args += ['-l', 'static='+module]
    subprocess.run(args, cwd=tree, check=True)
    # Force Cargo to notice a changed native archive on repeat runs.
    digest = hashlib.sha256((work / 'libcli_k.rlib').read_bytes()).hexdigest()
    for module in ('excerpt.rs', 'diff.rs'):
        dest = tree / 'contract/cli/src' / module
        original = (source / 'contract/cli/src' / module).read_bytes()
        assert dest.read_bytes() == original
        tests = original[original.index(b'#[cfg(test)]\nmod tests {'):]
        dest.write_bytes((adapters / module).read_bytes() + f'\n// {digest}\n'.encode() + tests)
        assert dest.read_bytes().endswith(tests)


if __name__ == '__main__':
    {'stock': stock, 'install': install}[sys.argv[1]]()
