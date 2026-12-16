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


PUBLIC = TYPES.parent/'shared/groups/fields.lsrk'
EXTRA = '// Additional owner records.'
PROVIDERS = {
    Path(f'shared/groups/{unit}.lsrk'): re.compile(
        rf'^from "{unit}\.lsrk" import (\w+)[ \t]*(?://[^\n]*)?$', re.M)
    for unit in ('operations', 'callbacks')
}


def with_operations(paths):
    paths = list(paths)
    for provider, pattern in PROVIDERS.items():
        if provider not in paths and any(pattern.search(p.read_text()) for p in paths):
            paths.append(provider)
    return paths


def additions():
    extra = PUBLIC.read_text().split(EXTRA, 1)[1].split('\n', 1)[1]
    return re.sub(r'^pub record ', 'record ', extra, flags=re.M)


def declarations():
    shared = TYPES.read_text()+'\n'+additions()
    entries = {}
    for entry in RECORD.finditer(shared):
        fields = dict(line.strip().split(': ') for line in entry[2].splitlines())
        assert entry[1] not in entries, entry[1]
        entries[entry[1]] = (entry[0], fields, all(t in INTEGER or (t in entries and entries[t][2]) for t in fields.values()))
    assert len(entries) == len(re.findall(r'^record ', shared, re.M))
    return entries


def example(name, records, used):
    # Every occurrence gets a different number, even in sibling spans.
    checks = []
    def construct(t, path):
        if t in INTEGER:
            value = str(1 + len(checks))
            checks.append(path+'=='+value)
            return value
        used.add(t)
        args = [k+': '+construct(child, path+'.'+k) for k, child in records[t][1].items()]
        return t+'('+', '.join(args)+')'
    return construct(name, 'v'), ' and '.join(checks)


def joined_fragment(path):
    """Coalesce the shared provider imports of independent group consumers."""
    if path.parent == BASE:
        return base_source(path)
    text = path.read_text()
    if path == Path('types.lsrk'):
        return text+'\n'+additions()
    if path.parent == Path('shared'):
        return re.sub(r'^pub (record |fn )', r'\1', text, flags=re.M)
    if '"fields.lsrk"' not in text and not any(pattern.search(text) for pattern in PROVIDERS.values()):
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
    for provider, pattern in PROVIDERS.items():
        if not pattern.search(body):
            continue
        exported = set(re.findall(r'^pub fn (\w+)\(', provider.read_text(), re.M))
        for name in pattern.findall(body):
            if name not in exported or name in imports:
                raise ValueError(f'{path}: invalid shared operation import {name}')
            imports.add(name)
        body = pattern.sub('', body)
    if path in PROVIDERS:
        body = re.sub(r'^pub fn ', 'fn ', body, flags=re.M)
    used = set(re.findall(r'\b\w+\b', re.sub(r'//[^\n]*', '', body)))
    if imports - used:
        raise ValueError(f'{path}: unused shared imports {sorted(imports - used)}')
    return body


def stage(directory, source=None):
    directory.mkdir(exist_ok=True, parents=True)
    records = declarations()
    plain = {k: v[0] for k, v in records.items() if v[2]}
    public = PUBLIC
    expected = '\n'.join('pub '+decl for decl in plain.values())
    declarations_text = public.read_text()
    normalized = ''.join(line for line in declarations_text.splitlines(keepends=True) if not line.startswith(EXTRA))
    assert normalized == expected, 'shared fields differ from frozen layouts'
    (directory/'fields.lsrk').write_bytes(public.read_bytes())
    if source is None:
        return list(plain)
    body = source.read_text()
    for decl in plain.values():
        assert body.count(decl) == 1
        body = body.replace(decl, '')
    used = set(re.findall(r'\b\w+\b', re.sub(r'//[^\n]*', '', body)))
    needed = [name for name in plain if name in used]
    imports = [f'from "fields.lsrk" import {name}\n' for name in needed]
    # Mutants are self-contained. The production and integration graphs
    # use each published module itself and edit its records across the call.
    providers = sorted(Path('shared').glob('*.lsrk'))
    providers.extend(p for p in PROVIDERS if joined_fragment(p) in body)
    for shared in providers:
        if shared.name.endswith('_test.lsrk'):
            continue
        fragment = joined_fragment(shared)
        assert body.count(fragment) == 1, shared
        body = body.replace(fragment, '')
        (directory/shared.name).write_bytes(shared.read_bytes())
        # The receiving module must import record types used only by
        # inference as well, such as the result of gs_slot_claim.
        public = shared.read_text()
        signatures = re.findall(r'^pub fn (\w+)(.*)$', public, re.M)
        seen = set(re.findall(r'\b\w+\b', body))
        for name, signature in signatures:
            if name in seen:
                seen.update(re.findall(r'\b\w+\b', signature))
        for symbol in re.findall(r'^pub (?:fn|record) (\w+)', public, re.M):
            if symbol in seen:
                imports.append(f'from "{shared.name}" import {symbol}\n')
                needed.append(symbol)
    (directory/source.name).write_text(''.join(imports)+body)
    return needed


def check_operation_imports(folder, run):
    # A group can use the same imports in a direct client and in the
    # crate join. Check both the inline mutation copy and staged graph.
    providers = sorted(p for p in Path('shared').glob('*.lsrk') if not p.name.endswith('_test.lsrk'))
    clients = [p.with_name(p.stem+'_test.lsrk') for p in PROVIDERS]
    roots = with_operations([Path('types.lsrk'), *providers, *clients])
    assert all(roots.count(p) == 1 for p in PROVIDERS)
    source = folder/'group.lsrk'
    source.write_text('\n'.join(joined_fragment(p) for p in roots))
    run(os.environ['LASER'], 'check', source)
    names = stage(folder/'staged', source)
    for client, pattern in zip(clients, PROVIDERS.values()):
        expected = set(pattern.findall(client.read_text()))
        assert expected and expected <= set(names)
    run(os.environ['LASER'], 'check', folder/'staged'/source.name)


def exercise(work, run):
    laser = os.environ['LASER']
    folder = work/'records'
    records = declarations()
    accepted = stage(folder)
    check_operation_imports(folder, run)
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
            assert 'public record' in error and 'Copy layout' in error, error
            refused[name] = error.strip().split(': ')[-1]
            continue
        imports.append(f'from "fields.lsrk" import {name}\n')
        used = set()
        args, observe = example(name, records, used)
        line = ''.join(f'from "fields.lsrk" import {t}\n' for t in sorted(used))
        call = (f'pub fn test_gs_import_{name}() -> bool:\n'
                f'\tlet v={args}\n\treturn {observe}\n')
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
