"""Build the production store as one K program without a Rust workspace."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from dependencies import verify_snapshots
from groups import SCHEMA, SPECIAL, sources
from records import declarations, joined_fragment, stage


def production():
    # The coverage check needs Rust. Build order only needs the published DAG.
    writers = {}
    with Path('GROUPS.tsv').open() as table:
        rows = csv.DictReader(table, delimiter='\t')
        if rows.fieldnames != SCHEMA:
            raise ValueError('Invalid GROUPS.tsv header')
        for row in rows:
            name, needs = row['group'], row['needs']
            if not re.fullmatch('[a-z0-9_]+', name) or name in writers:
                raise ValueError(f'Invalid or repeated group {name}')
            if needs != '-' and not set(needs.split(',')) <= writers.keys():
                raise ValueError(f'Out of order dependencies for {name}: {needs}')
            writers[name] = {}

    # sources() includes the dynamic transitions but deliberately separates
    # the persistent owner declarations and caller-buffer implementations.
    paths = sources(writers)
    for name, info in writers.items():
        if not info['sources']:
            raise ValueError(f'No K sources for {name}')
    for folder in [*map(Path, writers), Path('shared')]:
        for unit in sorted(folder.rglob('*.lsrk')):
            if {'oracle', 'repro'}.intersection(unit.parts) or unit.name.endswith('_test.lsrk'):
                continue
            if unit != Path('shared/groups/fields.lsrk') and unit not in paths:
                paths.append(unit)
    missing = SPECIAL - {str(p) for p in paths}
    if missing:
        raise ValueError(f'Missing bounded implementations: {sorted(missing)}')
    return [p for p in paths if not p.name.endswith('_test.lsrk')]


def fragment(path, modules):
    text = joined_fragment(path)

    # Owners may reuse another file from their own group. Resolve a sibling
    # first, then a shared module. Never borrow a same-named file from another group.
    def resolve(match):
        provider, symbol = match.groups()
        local = path.parent / provider
        module = local if local in modules else Path('shared') / provider
        if Path(provider).name != provider or symbol not in modules.get(module, ()):
            raise ValueError(f'{path}: unresolved {provider} import {symbol}')
        return ''

    text = re.sub(r'^from "([^"]+)" import (\w+)$', resolve, text, flags=re.M)
    if path.parent != Path('shared/core'):
        return text
    if path.name == 'meter.lsrk':
        snapshot = 'pub ' + declarations()['GsPresentWork'][0]
        if text.count(snapshot) != 1:
            raise ValueError('meter.lsrk must match the frozen GsPresentWork')
        text = text.replace(snapshot, '')
    return re.sub(r'^pub (record|fn) ', r'\1 ', text, flags=re.M)


def compile_target(source, target):
    # Both builds consume exactly the same program, including owner bodies.
    # --owner generates separate host bindings and invokes rustc. That
    # belongs to the integration suite, never to this K-only gate.
    if target == 'native64':
        artifact = source.with_name('libstore.a')
        output, magic = '--static-lib', b'!<arch>\n'
    else:
        artifact = source.with_suffix('.wasm')
        output, magic = '-o', b'\0asm\x01\0\0\0'
    args = [os.environ['LASER'], 'build', source, '--target='+target,
            '--release', '--lean', output, artifact, '--json']
    result = subprocess.run(args, text=True, stdout=subprocess.PIPE)
    if result.returncode:
        raise SystemExit(result.stdout or f'Build failed for {target}')
    data = json.loads(result.stdout)
    if data.get('ok') is not True or data.get('verification_mode') != 'lean4':
        raise RuntimeError(f'Incomplete Lean build for {target}')
    with artifact.open('rb') as binary:
        if binary.read(len(magic)) != magic or not binary.read(1):
            raise RuntimeError(f'Invalid {target} output')
    approved, total = data['lean_approved'], data['lean_total']
    print(f'{target}: {artifact.stat().st_size} bytes, Lean approved '
          f'{approved}/{total}, {total-approved} runtime checks', flush=True)


def build():
    verify_snapshots()
    paths = production()
    modules = {p: set(re.findall(r'^pub (?:record|fn) (\w+)', p.read_text(), re.M))
               for p in paths}
    text = '\n'.join(fragment(p, modules) for p in paths)
    owners = re.findall(r'^owner (\w+):', text, re.M)
    required = {'GsSlab', 'GsSlots', 'GsHolds', 'GsWork', 'GsSchema', 'GsByteColumn', 'GsHistory'}
    missing = required.difference(owners)
    if missing:
        raise ValueError(f'Missing store owners: {sorted(missing)}')
    with tempfile.TemporaryDirectory(prefix='store-build-') as folder:
        work = Path(folder)
        # Verify the public records agree with the frozen layout. The single
        # compilation unit already contains these definitions exactly once.
        stage(work)
        source = work/'store.lsrk'
        source.write_text(text)
        print(f'Joined {len(paths)} production files and {len(owners)} owners', flush=True)
        compile_target(source, 'native64')
        compile_target(source, 'wasm32')


if __name__ == '__main__':
    build()
