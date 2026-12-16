"""Build the landed Loop modules against a single declaration graph."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import native
import services


def inventory():
    with Path('GROUPS.tsv').open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def sources(group):
    folder = Path(group)
    order = folder / 'order'
    if order.is_file():
        paths = [folder / p.strip() for p in order.read_text().splitlines()
                 if p.strip() and not p.lstrip().startswith('#')]
    else:
        paths = sorted(folder.glob('*.lsrk'))
    assert len(set(paths)) == len(paths)
    return paths


# The vendored TOML modules certify no_alloc across text and number, which
# needs one module. Every group imports these names from a joined base.lsrk.
BASE = [Path('vendor/base', n) for n in ('fields.lsrk', 'number.lsrk', 'text.lsrk')] + \
       [Path('vendor/toml', n + '.lsrk') for n in ('reader', 'position', 'diagnostic', 'render', 'projection', 'map')]

BASE_NAMES = {name for path in BASE for name in
              re.findall(r'^pub (?:fn|record|enum|const) (\w+)', path.read_text(), re.M)}


def base_module(folder):
    lines = [line for path in BASE for line in path.read_text().splitlines(keepends=True)
             if not line.startswith('from "')]
    (folder / 'base.lsrk').write_text(''.join(lines))
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in BASE}


def group_source(folder, group, paths):
    # Only fragments that share private names are assembled as one module.
    # An additional record round trip makes each module part of the test graph.
    if group == 'process':
        # The units module imports these records and decimal helpers.
        # Keep one byte-identical module per file in the common graph.
        for path in paths:
            if path.name in ('fields.lsrk', 'number.lsrk', 'text.lsrk'):
                if (folder/path.name).exists():
                    assert path.read_bytes() == (folder/path.name).read_bytes()
                else:
                    shutil.copy(path, folder)
        paths = [p for p in paths if p.name not in ('fields.lsrk','number.lsrk','text.lsrk')]
    imports = {'types.lsrk': ['LoSpan']}
    body = []
    for path in paths:
        for line in path.read_text().splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if not match:
                body.append(line)
                continue
            module, names = match.groups()
            if module.endswith('/types.lsrk') and set(module.split('/')[:-1]) <= {'.', '..'}:
                module = 'types.lsrk'
            # A group that carries a byte-identical copy of a vendored file
            # (the separate process services library) keeps it inline.
            # Otherwise a vendored name wins over a group fragment of the same
            # file name: base.lsrk declares every base_ name and the vendored
            # records (process's json fragment imports BaseJsonStep from
            # fields.lsrk).
            symbols = [symbol.strip() for symbol in names.split(',')]
            fragment = {p.name: p for p in paths}.get(module)
            vendored = {p.name: p for p in BASE}.get(module)
            if not fragment and INLINED.get(module, group + '.lsrk') != group + '.lsrk':
                module = INLINED[module]
            if vendored and fragment and fragment.read_bytes() == vendored.read_bytes():
                continue
            if vendored and all(x.startswith('base_') or x in BASE_NAMES for x in symbols):
                module = 'base.lsrk'
            elif fragment:
                continue
            target = imports.setdefault(module, [])
            for symbol in names.split(','):
                symbol = symbol.strip()
                if symbol not in target:
                    target.append(symbol)
    lines = [f'from "{file}" import ' + ', '.join(names) for file, names in imports.items()]
    hook = 'lo_join_span_' + group
    lines += body + ['', f'pub fn {hook}(loan: LoSpan) -> LoSpan:',
                     '\treturn LoSpan(start: loan.start, count: loan.count)']
    (folder / (group+'.lsrk')).write_text('\n'.join(lines)+'\n')
    return hook


def probe(folder, groups, shared=()):
    src = (folder/'types.lsrk').read_text()
    rows = {name: re.findall(r'\t(\w+): (\w+)', body) for name, body in
            re.findall(r'pub record (\w+):\n((?:\t.*\n)+)', src)}
    assert rows and len(rows) == src.count('pub record ')
    fields = sum(len(f) for f in rows.values())
    assert fields == len(re.findall(r'^\t\w+: ', src, re.M))
    declare = 'from "types.lsrk" import ' + ', '.join(rows)
    provider, calls, names = [declare], [], []
    for number, (name, members) in enumerate(rows.items(), 1):
        fn = 'lo_identity_' + name.lower()
        names.append(fn)
        provider += [f'pub fn {fn}(value: {name}) -> {name}:', '\treturn value']
        args = ', '.join(f'{key}: {i}' for i, (key, _) in enumerate(members, 1))
        calls.append(f'\tlet r{number}={fn}(value: {name}({args}))')
        for i, (key, _) in enumerate(members, 1):
            calls.append(f'\tif r{number}.{key}!={i}: return {number}')
    imports = [declare, 'from "provider.lsrk" import ' + ', '.join(names)]
    # A published shared module no landed group reads yet joins the graph
    # through its entry points: an export per entry of slices and scalars
    # passes its parameters through (an unused import is an error).
    passes = []
    staged = [f for f in folder.glob('*.lsrk') if f.name not in ('combined.lsrk', 'provider.lsrk')]
    for path in shared:
        if any(f'from "{path.name}" import' in f.read_text() for f in staged if f.name != path.name):
            continue
        entries = [e for e in re.findall(r'^pub fn (\w+)\((.*)\) -> (.+):$', path.read_text(), re.M)
                   if re.fullmatch(r'[\w, ]*(?::\s*(?:Slice\[\w+\]|u8|u32|u64|i64|bool)[\w, ]*)*', e[1].replace('edit ', ''))]
        if entries:
            imports.append(f'from "{path.name}" import ' + ', '.join(name for name, _, _ in entries))
        for name, params, result in entries:
            parts, depth, part = [], 0, ''
            for c in params:
                depth += {'[': 1, ']': -1}.get(c, 0)
                if c == ',' and depth == 0:
                    parts.append(part.strip())
                    part = ''
                else:
                    part += c
            if part.strip():
                parts.append(part.strip())
            args = ', '.join(re.match(r'((?:edit )?\w+)', p).group(1) + ':' for p in parts)
            call = f'{name}({args})'
            passes += ['@export_abi', f'pub fn lo_joined_{name}({params}) -> {result}:',
                       f'\t{call}' if result.strip() == 'unit' else f'\treturn {call}']
    for i, (group, hook) in enumerate(groups.items(), 1):
        imports.append(f'from "{group}.lsrk" import {hook}')
        calls.append(f'\tlet g{i}={hook}(loan: LoSpan(start: {i}, count: {i+1}))')
        calls.append(f'\tif g{i}.start!={i} or g{i}.count!={i+1}: return {len(rows)+i}')
    (folder/'provider.lsrk').write_text('\n'.join(provider)+'\n')
    consumer = imports + ['@export_abi', 'pub fn lo_test_records() -> u32:', *calls,
                          '\treturn 0', 'pub fn test_lo_records() -> u32:', '\treturn lo_test_records()', *passes]
    (folder/'combined.lsrk').write_text('\n'.join(consumer)+'\n')
    return dict(records=len(rows), fields=fields, group_round_trips=len(groups), shared_entries=len(passes) // 3)


def stamp(path):
    if path.is_file():
        stat = path.stat()
        return stat.st_ino, stat.st_mtime_ns, stat.st_ctime_ns, stat.st_size


def stage(folder, report):
    """Copy the shared types, the published shared modules and the vendored
    base into folder. Returns the shared modules."""
    shutil.copy('types.lsrk', folder)
    # Published shared modules are imported by name; their tests stay in shared/.
    shared = [p for p in sorted(Path('shared').glob('*.lsrk')) if not p.stem.endswith('_test')]
    for path in shared:
        shutil.copy(path, folder)
    report['shared'] = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in shared}
    # tree_digest.lsrk and inventory's hash.lsrk import the vendored SHA-256
    # (base snapshot 007) by its file name. Every group's copy must match.
    users = [p for p in [*shared, *Path('.').glob('*/*.lsrk')] if 'from "digest.lsrk"' in p.read_text()]
    if users:
        vendored = Path('process/vendor/base/digest.lsrk')
        for copy in Path('.').glob('*/vendor/base/digest.lsrk'):
            assert copy.read_bytes() == vendored.read_bytes(), copy
        shutil.copy(vendored, folder)
        report['vendored'] = {str(vendored): hashlib.sha256(vendored.read_bytes()).hexdigest()}
    if Path('units/diagnostic.lsrk').exists():
        # The separate process services still build against these files.
        for name in ('text.lsrk', 'number.lsrk', 'fields.lsrk'):
            shutil.copy(Path('vendor/base')/name, folder)
    report['base'] = base_module(folder)
    report['vendored'] = {**report.get('vendored', {}), **stage_vendored(folder, shared)}
    # A shared module reads base names from base.lsrk and an inlined
    # vendored module from the group that joins it, as a group does
    # (json_read.lsrk reads pull, ignore and json from process.lsrk).
    for path in shared:
        (folder / path.name).write_text(base_imports(path.read_text()))
    return shared


def base_imports(text):
    """Imports of the base files whose names base.lsrk declares, read from
    base.lsrk, as group_source reads a group's."""
    files = {p.name for p in BASE}
    lines = []
    for line in text.splitlines(keepends=True):
        match = re.fullmatch(r'from "([^"]+)" import (.+)\n?', line)
        if match and match.group(1) in files:
            symbols = [x.strip() for x in match.group(2).split(',')]
            if all(x.startswith('base_') or x in BASE_NAMES for x in symbols):
                line = f'from "base.lsrk" import {match.group(2)}\n'
        elif match and match.group(1) in INLINED:
            line = f'from "{INLINED[match.group(1)]}" import {match.group(2)}\n'
        lines.append(line)
    return ''.join(lines)


# A vendored file a group joins into its own module, byte for byte (process
# joins json, pull, radix and ignore): every other group reads its names
# from that group's module, as one declaration of a name per graph allows.
INLINED = {}


def stage_vendored(folder, shared):
    """Stage each other vendored module a group imports by file name: one
    copy, the same bytes in every group that vendors it, with its base
    imports read from base.lsrk. A module a group joins inline is read from
    that group's module instead (INLINED)."""
    copies = {}
    for path in sorted([*Path('vendor').rglob('*.lsrk'), *Path('.').glob('*/vendor/**/*.lsrk')]):
        copies.setdefault(path.name, []).append(path)
    groups = [row['group'] for row in inventory()]
    INLINED.clear()
    joined = {}
    for group in groups:
        for path in sources(group):
            if 'vendor' in path.parts and path.name not in {p.name for p in BASE}:
                assert joined.setdefault(path.name, path).parent.parts[0] == group, ('joined twice', str(path))
                INLINED[path.name] = group + '.lsrk'
    # A group that reads an inlined module from another group's module must
    # vendor the same bytes, if it vendors the file at all.
    for group in groups:
        own = {p.name for p in sources(group)}
        for path in sources(group):
            for module in re.findall(r'^from "([^"]+)" import', path.read_text(), re.M):
                if module in INLINED and module not in own and INLINED[module] != group + '.lsrk':
                    for copy in Path(group).glob(f'vendor/**/{module}'):
                        assert copy.read_bytes() == joined[module].read_bytes(), \
                            ('vendored copies differ', str(copy), str(joined[module]))
    skip = {'types.lsrk', 'base.lsrk', 'digest.lsrk', *(p.name for p in BASE), *(p.name for p in shared),
            *(g + '.lsrk' for g in groups), *INLINED}
    pending = []
    for group in groups:
        own = {p.name for p in sources(group)}
        for path in sources(group):
            pending += [m for m in re.findall(r'^from "([^"]+)" import', path.read_text(), re.M) if m not in own]
    # The lead's own vendored copy of an inlined module must be the bytes
    # the group joins, as shared modules read it from that group.
    for path in shared:
        for module in re.findall(r'^from "([^"]+)" import', path.read_text(), re.M):
            pending.append(module)
            if module in INLINED and Path('vendor/base', module).exists():
                assert Path('vendor/base', module).read_bytes() == joined[module].read_bytes(), \
                    ('vendored copies differ', 'vendor/base/' + module, str(joined[module]))
    staged = {}
    while pending:
        name = Path(pending.pop()).name
        if name in skip or name in staged or name not in copies:
            continue
        first = copies[name][0]
        for copy in copies[name]:
            assert copy.read_bytes() == first.read_bytes(), ('vendored copies differ', str(first), str(copy))
        text = first.read_text()
        (folder / name).write_text(base_imports(text))
        staged[name] = str(first)
        pending += re.findall(r'^from "([^"]+)" import', text, re.M)
    return {path: hashlib.sha256(Path(path).read_bytes()).hexdigest() for path in staged.values()}


def build(run, work):
    """check.sh build: every landed group's K joined in one graph, built for
    native and wasm32 with the Lean check, and the process services archives.
    No test, no replay and no Rust build."""
    laser = os.environ['LASER']
    report = dict(groups={}, absent=[])
    with tempfile.TemporaryDirectory(dir=work) as temp:
        folder = Path(temp)
        shared = stage(folder, report)
        hooks = {}
        for row in inventory():
            group = row['group']
            paths = sources(group)
            if not paths:
                report['absent'].append(group)
                continue
            print('Joining', group, len(paths), 'files', flush=True)
            report['groups'][group] = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}
            hooks[group] = group_source(folder, group, paths)
        report.update(probe(folder, hooks, shared))
        for kind, args in [('native', ['--static-lib', 'libloop.a', '--emit-abi', 'abi']),
                           ('wasm32', ['--target=wasm32', '-o', 'loop.wasm'])]:
            cmd = [laser, 'build', 'combined.lsrk', '--release', '--lean', *args, '--json']
            result = json.loads(run(cmd, cwd=folder))
            assert result['ok'] and result['verification_mode'] == 'lean4', result
            report[kind] = dict(command='laser '+' '.join(cmd[1:]), approved=result['lean_approved'],
                                residual=result['lean_total']-result['lean_approved'])
            print(kind, report[kind], flush=True)
        if 'process' in hooks and Path('process/services').is_file():
            report['process_services'] = services.build(run, laser, folder, group_source, sources('process'))
    return report


def check_group(directory, env):
    # Some groups ship an earlier evidence file with the source. Keep it
    # available to their own check, but never report it as a new run.
    output = directory/'evidence.json'
    before = stamp(output)
    status = subprocess.run(['bash','check.sh'], cwd=directory, env=env)
    result = dict(command=f'cd {directory.name} && bash check.sh', exit=status.returncode)
    after = stamp(output)
    if after is not None and after != before:
        try:
            result['evidence'] = json.loads(output.read_text())
        except (UnicodeError, ValueError) as error:
            result['error'] = str(error)
    elif after is not None:
        result['unchanged_evidence'] = True
    return result


def combined(run, evidence, work, launch=True):
    laser = os.environ['LASER']
    groups = {}
    report = evidence['combined'] = dict(groups=groups, absent=[], checks={})
    failed = []
    with tempfile.TemporaryDirectory(dir=work) as temp:
        folder = Path(temp)
        shared = stage(folder, report)
        if shared and launch:
            report['checks']['shared'] = check_group(Path('shared'), dict(os.environ))
            if report['checks']['shared']['exit']:
                failed.append('shared')
        hooks = {}
        for row in inventory():
            group = row['group']
            paths = sources(group)
            check = Path(group) / 'check.sh'
            if not paths and not check.exists():
                report['absent'].append(group)
                continue
            print('Joining', group, *paths, flush=True)
            if group != 'schedule' and launch:
                if not check.is_file():
                    failed.append(group)
                    report['checks'][group] = {'error': 'missing check.sh'}
                else:
                    # Keep group-produced evidence and builds in scratch. Preserve
                    # the shared crate root and siblings by relative path.
                    workspace = folder/'staging'/'examples'/'exact3'/'loop'
                    workspace.mkdir(parents=True, exist_ok=True)
                    for sibling in Path('..').resolve().iterdir():
                        other = workspace.parent/sibling.name
                        if sibling.name != 'loop' and not other.exists():
                            other.symlink_to(sibling)
                    for sibling in Path.cwd().iterdir():
                        dest = workspace/sibling.name
                        if dest.is_symlink():
                            dest.unlink()
                        if sibling.name == group:
                            shutil.copytree(sibling, dest)
                        elif not dest.exists():
                            dest.symlink_to(sibling)
                    env = dict(os.environ)
                    if group != 'units':
                        env['CARGO_TARGET_DIR'] = str(work/'group-targets'/group)
                    Path(env['CARGO_TARGET_DIR']).mkdir(parents=True, exist_ok=True)
                    env.update(K_PIN=evidence['laser'], EXACT3_PIN=evidence['exact3'])
                    result = report['checks'][group] = check_group(workspace/group, env)
                    if result['exit'] or 'error' in result:
                        failed.append(group)
            if not paths:
                failed.append(group)
                continue
            groups[group] = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}
            hooks[group] = group_source(folder, group, paths)
        assert 'schedule' in hooks
        report.update(probe(folder, hooks, shared))
        for kind, args in [('native', ['--static-lib', 'libloop.a','--emit-abi','abi']),
                           ('wasm32', ['--target=wasm32','-o','loop.wasm'])]:
            cmd = [laser, 'build','combined.lsrk','--release','--lean',*args,'--json']
            result = json.loads(run(cmd, cwd=folder))
            assert result['ok'] and result['verification_mode']=='lean4'
            report[kind] = dict(command='laser '+' '.join(cmd[1:]), approved=result['lean_approved'],
                                residual=result['lean_total']-result['lean_approved'])
        result = json.loads(run([laser,'test','combined.lsrk','--json'],cwd=folder))
        assert result['ok'] and len(result['arms'])==3 and result['passed']>0
        # Update 7: an entry error leaves failed at 0. Require the one entry complete.
        assert result['entry_errors']==0 and [e['path'].rsplit('/',1)[-1] for e in result['entries']]==['combined.lsrk'] and result['entries'][0]['status']=='complete', result['entries']
        assert len(result['entries'][0]['tests'])==result['passed'] and all(t['status']=='passed' for t in result['entries'][0]['tests'])
        report['test'] = dict(command='laser test combined.lsrk --json', passed=result['passed'],
                              arms=result['arms'])
        run(['node','oracle/records.js',folder/'loop.wasm'])
        report['records_command'] = 'node oracle/records.js loop.wasm'
        report['observations'] = int(run(['node','oracle/wasm.js',folder/'loop.wasm',
                                          'oracle/vectors.jsonl']))
        if 'units' in hooks:
            report['unit_observations'] = int(run(['node','units/oracle/wasm.js',folder/'loop.wasm',
                                                   'units/oracle/vectors.jsonl']))
        report['wasm_validation'] = ['node oracle/wasm.js loop.wasm oracle/vectors.jsonl']
        if 'process' in hooks:
            report['process'] = int(run(['node','process/oracle/wasm.js',folder/'loop.wasm',
                                         'process/oracle/vectors.json']))
            report['wasm_validation'].append('node process/oracle/wasm.js loop.wasm process/oracle/vectors.json')
            report['process_text'] = int(run(['node','oracle/process.js',folder/'loop.wasm',
                                              'process/oracle/vectors.json']))
            report['wasm_validation'].append('node oracle/process.js loop.wasm process/oracle/vectors.json')
            if Path('process/services').is_file():
                report['process_services'] = services.check(run, laser, folder, group_source, sources('process'))
        if 'units' in hooks:
            report['wasm_validation'].append('node units/oracle/wasm.js loop.wasm units/oracle/vectors.jsonl')
            report['price_events'] = int(run(['node','units/oracle/budget.js',folder/'loop.wasm',
                                              'units/oracle/events.jsonl']))
            report['wasm_validation'].append('node units/oracle/budget.js loop.wasm units/oracle/events.jsonl')
            report['rankings'] = int(run(['node','units/oracle/rank.js',folder/'loop.wasm',
                                           'units/oracle/rank.tsv']))
            report['wasm_validation'].append('node units/oracle/rank.js loop.wasm units/oracle/rank.tsv')
            report['closures'] = int(run(['node','units/oracle/graph.js',folder/'loop.wasm',
                                           'units/oracle/graph.jsonl']))
            report['wasm_validation'].append('node units/oracle/graph.js loop.wasm units/oracle/graph.jsonl')
            trigger = ['node','units/oracle/triggers.js',folder/'loop.wasm','both',
                       'units/oracle/triggers.jsonl']
            report['trigger_runs'] = int(run(trigger))
            report['wasm_validation'].append('node units/oracle/triggers.js loop.wasm both units/oracle/triggers.jsonl')
            report['products'] = int(run(['node','units/oracle/resources.js',folder/'loop.wasm',
                                           'units/oracle/resources.jsonl']))
            report['wasm_validation'].append('node units/oracle/resources.js loop.wasm units/oracle/resources.jsonl')
            report['arguments'] = int(run(['node','units/oracle/flags.js',folder/'loop.wasm',
                                           'units/oracle/flags.tsv']))
            report['wasm_validation'].append('node units/oracle/flags.js loop.wasm units/oracle/flags.tsv')
            report['lookups'] = int(run(['node','units/oracle/lookup.js',folder/'loop.wasm',
                                         'units/oracle/lookup.jsonl']))
            report['wasm_validation'].append('node units/oracle/lookup.js loop.wasm units/oracle/lookup.jsonl')
            report['wide'] = int(run(['node','units/oracle/wide.js',folder/'loop.wasm',
                                         'units/oracle/wide.jsonl']))
            report['wasm_validation'].append('node units/oracle/wide.js loop.wasm units/oracle/wide.jsonl')
            report['grammar'] = int(run(['node','units/oracle/command.js',folder/'loop.wasm',
                                          'units/oracle/command.jsonl']))
            report['wasm_validation'].append('node units/oracle/command.js loop.wasm units/oracle/command.jsonl')
            report['margins'] = int(run(['node','units/oracle/margin.js',folder/'loop.wasm',
                                          'units/oracle/margin.jsonl']))
            report['wasm_validation'].append('node units/oracle/margin.js loop.wasm units/oracle/margin.jsonl')
            calls, shorts = map(int, run(['node','units/oracle/report.js',folder/'loop.wasm',
                                          'units/oracle/report.jsonl']).split())
            report['reports'] = dict(calls=calls, short_loans=shorts)
            report['wasm_validation'].append('node units/oracle/report.js loop.wasm units/oracle/report.jsonl')
            report['scope'] = int(run(['node','units/oracle/scope.js',folder/'loop.wasm',
                                        'units/oracle/scope.jsonl']))
            report['wasm_validation'].append('node units/oracle/scope.js loop.wasm units/oracle/scope.jsonl')
            report['review'] = int(run(['node','units/oracle/review.js',folder/'loop.wasm',
                                         'units/oracle/review.jsonl']))
            report['wasm_validation'].append('node units/oracle/review.js loop.wasm units/oracle/review.jsonl')
            report['route'] = int(run(['node','units/oracle/route.js',folder/'loop.wasm',
                                        'units/oracle/route.jsonl']))
            report['wasm_validation'].append('node units/oracle/route.js loop.wasm units/oracle/route.jsonl')
            report['covered'] = int(run(['node','units/oracle/covered.js',folder/'loop.wasm',
                                        'units/oracle/covered.jsonl']))
            report['wasm_validation'].append('node units/oracle/covered.js loop.wasm units/oracle/covered.jsonl')
            report['chain'] = int(run(['node','units/oracle/chain.js',folder/'loop.wasm',
                                         'units/oracle/chain.jsonl']))
            report['wasm_validation'].append('node units/oracle/chain.js loop.wasm units/oracle/chain.jsonl')
            report['membership'] = int(run(['node','units/oracle/membership.js',folder/'loop.wasm',
                                              'units/oracle/membership.jsonl']))
            report['wasm_validation'].append('node units/oracle/membership.js loop.wasm units/oracle/membership.jsonl')
            report['index'] = int(run(['node','units/oracle/index.js',folder/'loop.wasm',
                                      'units/oracle/index.jsonl']))
            report['wasm_validation'].append('node units/oracle/index.js loop.wasm units/oracle/index.jsonl')
            report['endpoints'] = int(run(['node','units/oracle/endpoints.js',folder/'loop.wasm',
                                          'units/oracle/endpoints.jsonl']))
            report['wasm_validation'].append('node units/oracle/endpoints.js loop.wasm units/oracle/endpoints.jsonl')
            report['timing'] = int(run(['node','units/oracle/timing.js',folder/'loop.wasm',
                                      'units/oracle/timing.jsonl']))
            report['wasm_validation'].append('node units/oracle/timing.js loop.wasm units/oracle/timing.jsonl')
            report['workspaces'] = int(run(['node','units/oracle/workspaces.js',folder/'loop.wasm',
                                      'units/oracle/workspaces.jsonl']))
            report['wasm_validation'].append('node units/oracle/workspaces.js loop.wasm units/oracle/workspaces.jsonl')
            report['warning_order'] = int(run(['node','units/oracle/warning_order.js',folder/'loop.wasm',
                                      'units/oracle/warning_order.jsonl']))
            report['wasm_validation'].append('node units/oracle/warning_order.js loop.wasm units/oracle/warning_order.jsonl')
            report['copies'] = int(run(['node','units/oracle/copies.js',folder/'loop.wasm',
                                      'units/oracle/copies.jsonl']))
            report['wasm_validation'].append('node units/oracle/copies.js loop.wasm units/oracle/copies.jsonl')
            for name in ('settings', 'projection', 'limits', 'definition', 'selection', 'declared', 'decode'):
                if Path(f'units/oracle/{name}.js').exists():
                    report[name] = int(run(['node', f'units/oracle/{name}.js', folder/'loop.wasm',
                                            f'units/oracle/{name}.jsonl']).split()[0])
                    report['wasm_validation'].append(f'node units/oracle/{name}.js loop.wasm units/oracle/{name}.jsonl')
        if launch and 'units' in hooks and 'units' not in failed:
            unit = report['checks']['units']['evidence']
            assert unit['passed'] and unit['laser']==evidence['laser'] and unit['exact3']==evidence['exact3']
            cases = set(evidence['stock']['cases']+unit['adapter']['cases'])
            cases.add(evidence['rung3']['contract'])
            report['adapter'] = native.combined(run, work, folder, cases)
        print('Joined', list(hooks), report['records'], 'records,', report['fields'], 'fields,',
              report['observations'], 'scheduler observations', flush=True)
    if failed:
        raise RuntimeError(f'Group checks incomplete: {failed}')
