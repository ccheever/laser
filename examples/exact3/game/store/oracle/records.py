"""Stage native record imports without changing a field in types.lsrk."""
import json
import os
from pathlib import Path
import re
import sys
from dependencies import BASE, base_source

RECORD = re.compile(r'^record (\w+):\n((?:\t\w+: \w+\n)+)', re.M)
INTEGER = {'u8', 'u32', 'u64', 'i32', 'i64'}
TYPES = Path(__file__).resolve().parents[1] / 'types.lsrk'


def declarations():
    shared = TYPES.read_text()
    entries = {}
    for entry in RECORD.finditer(shared):
        fields = dict(line.strip().split(': ') for line in entry[2].splitlines())
        entries[entry[1]] = (entry[0], fields, set(fields.values()) <= INTEGER)
    assert len(entries) == len(re.findall(r'^record ', shared, re.M))
    return entries


def joined_fragment(path):
    """Coalesce the shared provider imports of independent group consumers."""
    if path.parent == BASE:
        return base_source(path)
    text = path.read_text()
    if '"fields.lsrk"' not in text:
        return text
    records = declarations()
    imports = set()

    def local(match):
        name = match[1]
        if name in imports or name not in records or not records[name][2]:
            raise ValueError(f'{path}: invalid shared record import {name}')
        imports.add(name)
        return ''

    # The join supplies types.lsrk once. stage() later imports the referenced
    # public declarations once on the root. Leave all other imports intact.
    body = re.sub(r'^from "fields\.lsrk" import (\w+)[ \t]*(?://[^\n]*)?$', local, text, flags=re.M)
    used = set(re.findall(r'\b\w+\b', re.sub(r'//[^\n]*', '', body)))
    if imports - used:
        raise ValueError(f'{path}: unused shared imports {sorted(imports - used)}')
    return body


def stage(directory, source=None):
    directory.mkdir(exist_ok=True, parents=True)
    records = declarations()
    plain = {k: v[0] for k, v in records.items() if v[2]}
    (directory/'fields.lsrk').write_text('\n'.join('pub '+decl for decl in plain.values()))
    if source is None:
        return list(plain)
    body = source.read_text()
    for decl in plain.values():
        assert body.count(decl) == 1
        body = body.replace(decl, '')
    used = set(re.findall(r'\b\w+\b', re.sub(r'//[^\n]*', '', body)))
    needed = [name for name in plain if name in used]
    imports = [f'from "fields.lsrk" import {name}\n' for name in needed]
    (directory/source.name).write_text(''.join(imports)+body)
    return needed


def exercise(work, run):
    laser = os.environ['LASER']
    folder = work/'records'
    records = declarations()
    accepted = stage(folder)
    refused = {}
    calls = []
    imports, ops, entries = [], [], []
    provider = folder/'trial.lsrk'
    client = folder/'consumer.lsrk'
    for name, (decl, fields, plain) in records.items():
        # Supply private declarations too so an unavailable field type cannot
        # masquerade as the public-field restriction.
        provider.write_text(TYPES.read_text().replace(decl, 'pub '+decl))
        line = f'from "trial.lsrk" import {name}\n'
        if not plain:
            client.write_text(line+'pub fn gs_probe(n: u32) -> u32:\n\treturn n\n')
            error = run(laser, 'check', client, reject=True)
            assert 'public record fields require a fixed-width integer' in error, error
            refused[name] = error.strip().split(': ')[-1]
            continue
        imports.append(f'from "fields.lsrk" import {name}\n')
        args = ', '.join(f'{f}: {i}' for i, f in enumerate(fields, 1))
        observe = ' and '.join(f'v.{f}=={i}' for i, f in enumerate(fields, 1))
        call = (f'pub fn test_gs_import_{name}() -> bool:\n'
                f'\tlet v={name}({args})\n\treturn {observe}\n')
        client.write_text(line+call)
        run(laser, 'check', client)
        calls.append(call)
        ops.append(f'pub fn gs_pair_{name}(x: {name}) -> {name}:\n\treturn x\n')
        entries.append(f'from "ops.lsrk" import gs_pair_{name}\n')
    (folder/'ops.lsrk').write_text(''.join(imports)+'\n'+'\n'.join(ops))
    # The same group fragment can join the aggregate without duplicating
    # the imports supplied by the root or losing the original definition.
    assert joined_fragment(folder/'ops.lsrk').strip() == '\n'.join(ops).strip()
    crossed = []
    assert len(accepted) == len(calls)
    for name, call in zip(accepted, calls):
        init, check = call.split('\treturn ')
        crossed.append('@export_abi\n'+init.replace('let v=', 'let a=')
                       + f'\tlet v=gs_pair_{name}(x: a)\n\treturn '+check)
    client.write_text(''.join(imports+entries)+'\n'+'\n'.join(crossed))
    verdict = json.loads(run(laser, 'test', client, '--json'))
    assert verdict['ok'] and verdict['passed'] == len(accepted), verdict
    module = folder/'cross.wasm'
    run(laser, 'build', client, '--target=wasm32', '--release', '--lean', '-o', module)
    count = int(run('node', 'oracle/wasm.js', module))
    assert count == verdict['passed']
    return dict(records=len(records), qualified=accepted, refused=refused,
                tests=verdict['passed'], arms=verdict['arms'], wasm_tests=count)



def replay_graph(folder, suite):
    # The native ABI still needs the exported entry points on its root.
    # A K replay can import both of these record-valued calls directly.
    names = stage(folder, suite)
    root = folder/suite.name
    text = root.read_text()
    unit = joined_fragment(Path('base/present_work.lsrk'))
    assert text.count(unit) == 1
    (folder/'present_work.lsrk').write_text('from "fields.lsrk" import GsPresentWork\n'+unit)
    imports = ''.join('from "present_work.lsrk" import gs_present_work_'+method+'\n'
                      for method in ('default', 'equal'))
    root.write_text(imports+text.replace(unit, ''))
    return names


if __name__ == '__main__':
    print(' '.join(stage(Path(sys.argv[1]))))
