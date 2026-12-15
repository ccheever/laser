"""Install render adapters on a fresh copy. Leave the pinned tree intact."""
from pathlib import Path
import hashlib
import runpy
import os
import shutil
import subprocess
import sys

work = Path.cwd()
tree = work / 'tree'
source = Path(os.environ['RUST_TREE']).resolve()
adapters = Path(__file__).resolve().parent
groups = sys.argv[2].split(',') if len(sys.argv)>2 else ['render']
modules = ('excerpt', 'cap', 'diff') if 'render' in groups else ()
path_adapter = adapters.parents[1] / 'paths/oracle/adapter'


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
    for module in ('excerpt.rs', 'diff.rs', 'root.rs', 'workspace_policy.rs', 'resolve.rs', 'lib.rs', 'faces.rs', 'agent_manifest.rs', 'grants.rs', 'grants/literals.rs', 'lean.rs'):
        (tree / 'contract/cli/src' / module).touch()


def install():
    bindings = (adapters / 'link.rs').read_text() if 'render' in groups else ''
    libraries = list(modules)
    (work/'schema.args').unlink(missing_ok=True)
    if 'paths' in groups:
        paths = runpy.run_path(str(path_adapter / 'install.py'))
        artifacts = work.parent / 'cli-paths'
        runpy.run_path(str(path_adapter.parent/'directory.py'))['stage'](work, artifacts/'abi')
        (work / 'abi').mkdir(exist_ok=True)
        shutil.copyfile(artifacts/'libkfilesystem.a',work/'libkfilesystem.a')
        shutil.copyfile(artifacts/'schema.args',work/'schema.args')
        for module in paths['modules']:
            libraries.append(module)
            for name in ('lib'+module+'.a', 'abi/'+module+'.rs'):
                shutil.copyfile(artifacts/name, work/name)
        for module in ('resolve','manifest'):
            shutil.copyfile(artifacts/('abi/'+module+'.rs'), work/('abi/'+module+'.rs'))
        bindings += (path_adapter / 'link.rs').read_text()
    overlays = []
    for group in ('agent', 'grants', 'proof'):
        if group not in groups:
            continue
        directory = adapters.parents[1] / group / 'oracle/adapter'
        adapter = runpy.run_path(str(directory/'install.py'))
        artifacts = work.parent/('cli-'+group)
        (work/'abi').mkdir(exist_ok=True)
        for module in adapter['modules']:
            libraries.append(module)
            name = 'lib'+module+'.a'
            shutil.copyfile(artifacts/name,work/name)
        for module in adapter['bindings']:
            name = 'abi/'+module+'.rs'
            shutil.copyfile(artifacts/name,work/name)
        bindings += (directory/'link.rs').read_text()
        if group=='grants':
            bindings += (directory/'reader_link.rs').read_text()
        overlays.append(adapter['install'])
    (work / 'link.rs').write_text(bindings)
    args = ['rustc', '--edition=2024', '--crate-name', 'cli_k', '--crate-type', 'rlib',
            '-O', str(work / 'link.rs'), '-L', 'native='+str(work),
            '-o', str(work / 'libcli_k.rlib')]
    if 'paths' in groups:
        # Link the filesystem adapter against the stock test graph's libc.
        libc, = (tree/'target/debug').rglob('liblibc-*.rlib')
        args += ['--extern', 'libc='+str(libc)]
    for module in libraries:
        args += ['-l', 'static='+module]
    subprocess.run(args, cwd=tree, check=True)
    # Force Cargo to notice a changed native archive on repeat runs.
    digest = hashlib.sha256((work / 'libcli_k.rlib').read_bytes()).hexdigest()
    if 'paths' in groups:
        paths['install'](tree,source,digest,work.parent/'cli-paths')
    for overlay in overlays:
        overlay(tree,source,digest)
    if 'render' not in groups:
        return
    for module in ('excerpt.rs', 'diff.rs'):
        dest = tree / 'contract/cli/src' / module
        original = (source / 'contract/cli/src' / module).read_bytes()
        assert dest.read_bytes() == original
        tests = original[original.index(b'#[cfg(test)]\nmod tests {'):]
        dest.write_bytes((adapters / module).read_bytes() + f'\n// {digest}\n'.encode() + tests)
        assert dest.read_bytes().endswith(tests)


if __name__ == '__main__':
    {'stock': stock, 'install': install}[sys.argv[1]]()
