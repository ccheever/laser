"""Assemble the production groups and every published shared module for both targets."""
import csv
import shutil
from scope import published
from production import assemble, shared_imports
from source import groups, plan


def whole_crate(root, work):
    # A partial checkout must not silently produce a smaller library.
    graph = plan(root)
    rows = groups(root)
    with (root/'oracle/inventory.csv').open(newline='') as f:
        inventory = {r['rust_path']: r['kind'] for r in csv.DictReader(f)}
    paths = [p for row in rows for p in row['paths'].split(',')]
    if sorted(paths) != sorted(inventory):
        raise ValueError('GROUPS.tsv does not cover the pinned inventory exactly once')
    for row in rows:
        name = row['group']
        if name not in graph:
            raise ValueError('missing group '+name)
        if not graph[name] and any(inventory[p] == 'src' for p in row['paths'].split(',')):
            raise ValueError('empty production order for '+name)

    # A module with no caller cannot use an otherwise unused K import.
    # Join its definitions once, excluding the standalone test driver.
    parts = [assemble(root, work)]
    standalone = [folder/('xtc_'+folder.name+'.lsrk') for folder in published(root)]
    imported = shared_imports(root, [work/'xtc.lsrk', *standalone])
    # A standalone module can itself be the first caller of a sibling.
    for name, module in imported.items():
        shutil.copyfile(module, work/name)
    parts.extend(module.read_text() for module in standalone if module.name not in imported)
    imports, body = {}, []
    for part in parts:
        for line in part.splitlines():
            if line.startswith('from "'):
                module, names = line.split(' import ')
                symbols = imports.setdefault(module, {})
                for name in names.split(','):
                    symbols[name.strip()] = None
            else:
                body.append(line)
        body.append('')
    header = [module+' import '+', '.join(names) for module, names in imports.items()]
    text = '\n'.join(header+body)
    (work/'xtc.lsrk').write_text(text)
    return text


def check_outputs(work):
    for name, magic in [('libxtc.a', b'!<arch>\n'), ('libxtc.wasm', b'\0asm\1\0\0\0')]:
        with (work/name).open('rb') as f:
            if f.read(len(magic)) != magic or not f.read(1):
                raise ValueError('invalid joined output '+name)
    if not (work/'xtc.rs').stat().st_size:
        raise ValueError('empty native bindings')
