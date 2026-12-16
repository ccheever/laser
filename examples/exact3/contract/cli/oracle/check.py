"""Rebuild render artifacts under scratch. Only evidence is written to the checkout."""
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

repo = Path.cwd()
oracle = repo / 'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target / 'contract-check'
work.mkdir(exist_ok=True, parents=True)
os.environ['TMPDIR'] = str(work)
laser = os.environ['LASER']


def pin(name, variable, checkout):
    if 'KPORT' in os.environ:
        return subprocess.check_output(['cat', Path(os.environ['KPORT']) / name], text=True).strip()
    if variable in os.environ:
        return os.environ[variable]
    return subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=checkout, text=True).strip()


def compiler_pin():
    current = pin('compiler-pin', 'LASER_PIN', Path(laser).resolve().parent)
    if os.environ.get('K_PIN', current) != current:
        raise RuntimeError('compiler updated since starting the shell')
    return current


evidence = dict(exact3_pin=pin('exact3-pin', 'EXACT3_PIN', rust),
                compiler_pin=compiler_pin(),
                host=platform.platform(), rungs={'1': [], '2': [], '3': []})
failures = []
bench = sys.argv[1:] == ['bench']
group_only = sys.argv[1:] == ['--group']
suites = sys.argv[1:] and sys.argv[1]=='--suites'
if not bench and not group_only and not suites and sys.argv[1:]:
    raise SystemExit('usage: ./check.sh [bench]')


def clean(text):
    for path, replacement in [(laser, '$LASER'), (repo, '$CLI'), (work, '$WORK'),
                              (rust, '$RUST_TREE'), (target, '$CARGO_TARGET_DIR'),
                              (target.parent / 'contract-fixtures', '$FIXTURES'),
                              (os.environ['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR')]:
        text = text.replace(str(path), replacement)
    return text


def run(rung, name, args, cwd=work, mutant=False, audit=False, bypass=None):
    print(name, flush=True)
    entry = dict(name=name, cwd=clean(str(cwd)), command=clean(shlex.join(map(str, args))))
    result = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / (name + '.log')).write_bytes(result.stdout)
    text = result.stdout.decode(errors='replace')
    entry['exit'] = result.returncode
    parity = re.search(r'(\d+)/(\d+) passed \(Native', text)
    if parity:
        entry.update(passed=int(parity[1]), tests=int(parity[2]))
    if match := re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)', text):
        entry.update(approved=int(match[1]), residual=int(match[2]) - int(match[1]))
    ok = result.returncode == 0
    if mutant:
        ok = result.returncode != 0 and 'FAIL test_cli_' in text and parity is not None
        entry['refused'] = ok
    if bypass:
        ok = result.returncode == 7 and text.strip() == 'mismatch '+bypass
        entry['refused'] = ok
    if audit:
        # kmutate exits 1 on a survivor. Check the actual rows below.
        ok = result.returncode in (0, 1)
    if not ok:
        failures.append(name)
        entry['error'] = clean(text)[-1600:]
        print(entry['error'])
    evidence['rungs'][str(rung)].append(entry)
    return text


def save():
    evidence['failed_steps'] = list(failures)
    destination = repo / 'render/evidence.json'
    if suites:
        destination = work / 'suites.json'
    destination.write_text(json.dumps(evidence, indent=2)+'\n')


def inventory():
    rows = []
    groups = list(csv.DictReader((repo / 'GROUPS.tsv').open(), delimiter='\t'))
    expected = {}
    physical = {}
    for path in (rust / 'contract/cli').rglob('*.rs'):
        name = path.relative_to(rust).as_posix()
        data = path.read_bytes()
        expected[name] = data.count(b'\n') + 1
        physical[name] = expected[name] - int(not data or data.endswith(b'\n'))
    # Some group lanes report physical lines. The assignment counts the
    # final empty line too. Validate every table in its own convention
    # before aggregating with the assignment's line numbers.
    physical_groups = []
    counts = {}
    for group in groups:
        table = repo / group['group'] / 'coverage.csv'
        local = list(csv.DictReader(table.open()))
        assert sorted(row['rust_path'] for row in local) == sorted(group['paths'].split(',')), table
        reported = {r['rust_path']: int(r['rust_lines']) for r in local}
        pinned = {name: expected[name] for name in reported}
        if reported != pinned:
            assert reported == {name: physical[name] for name in reported}, table
            physical_groups.append(group['group'])
        counts.update(pinned)
        rows.extend(local)
    assert expected == counts and len(rows) == len(counts) == 372
    writers = set()
    assigned = []
    for group in groups:
        assert group['group'] not in writers
        assert group['needs'] == '-' or set(group['needs'].split(',')) <= writers
        writers.add(group['group'])
        assigned.extend(group['paths'].split(','))
    assert sorted(assigned) == sorted(expected)
    evidence['inventory'] = dict(files=len(rows), lines=sum(counts.values()), groups=len(groups),
                                 physical_line_tables=physical_groups)


def prepare():
    version = run(2, 'toolchain', ['rustc', '--version'], rust).strip()
    evidence['rustc_version'] = version
    channel = re.search(r'channel = "([^"]+)"', (rust / 'rust-toolchain.toml').read_text())[1]
    if version.split()[1] != channel:
        raise RuntimeError('wrong Rust toolchain for the oracle')
    if 'KPORT' in os.environ:
        evidence['pin_commands'] = ['cat $KPORT/exact3-pin', 'cat $KPORT/compiler-pin']
    for path in [repo / 'shared.lsrk', *sorted((repo / 'render').glob('*.lsrk')),
                 *(repo / 'vendor/base' / (n+'.lsrk') for n in ('fields', 'number', 'text'))]:
        shutil.copyfile(path, work / path.name)


def inline(name, label):
    source = (rust / 'contract/cli/src' / (name+'.rs')).read_text()
    body, tests = source.split('#[cfg(test)]\nmod tests {')
    tests = tests.rstrip().removesuffix('}')
    cases = re.findall(r'#\[test\]\s*fn (\w+)\(\)', tests)
    assert cases
    call = ''.join(case+'();' for case in cases)
    return body, f"mod inline_{label} {{" + tests.replace('#[test]', '') + f"pub fn run() {{ {call} }} }}\n"


def rustc(driver, *args):
    artifacts = [json.loads(line) for line in (work / 'rust.log').read_text().splitlines()
                 if line.startswith('{')]
    files = [Path(f) for a in artifacts if a.get('reason') == 'compiler-artifact'
             for f in a['filenames'] if f.endswith(('.rlib', '.so', '.dylib'))]
    deps = sorted({f.parent for f in files})
    contract = next(f for f in files if f.name == 'libcontract.rlib' or
                    (f.name.startswith('libcontract-') and f.suffix == '.rlib'))
    cmd = ['rustc', '--edition=2024', '-O', '-C', 'panic=abort', work / (driver+'.rs'), '-o', work / driver,
           '--extern', 'contract='+str(contract), *args]
    for directory in deps:
        if directory.is_dir():
            cmd += ['-L', 'dependency='+str(directory)]
    # Keep the evidence readable across Cargo versions and artifact layouts.
    (work / (driver+'.args')).write_text('\n'.join(map(str, cmd[1:]))+'\n')
    run(2, 'compile_'+driver, ['rustc', '@'+str(work / (driver+'.args'))], rust)


def harvest():
    src = rust / 'contract/cli'
    body, tests = inline('excerpt', 'quote')
    # Only widen the private function's visibility in the oracle copy.
    (work / 'original.rs').write_text(body.replace('fn quoted(', 'pub(super) fn quoted('))
    fixture = '''#[allow(dead_code)] mod original;
use contract::MAX_DIAGNOSTICS;
''' + tests
    diff, calls = inline('diff', 'diff')
    (work / 'diff.rs').write_text(diff)
    fmt = (src / 'tests/it/fmt.rs').read_text()
    small = fmt.split('fn fmt_check_diffs_and_exits')[1].split('fn fmt_check_accepts')[0]
    before, after, rewritten = re.findall(r'"component A.*?font-size=12\\n"', small)
    assert after == rewritten
    large = fmt.split('fn fmt_check_keeps_distant_edits_local')[1].split('std::fs::write')[0]
    source = large[large.index('let before = format!'):].strip()
    fixture += 'mod diff;\n'+calls+'fn fmt_inputs() {\n'
    fixture += f'unified("a.contract", {before}, {after});\n'
    fixture += source + '\nunified("a.contract", &before, &before.replace("text   ", "text "));\n}\n'
    (work / 'fixtures.rs').write_text(fixture)
    unsaved = (src / 'tests/it/unsaved.rs').read_text()
    (work / 'unsaved.txt').write_text(json.loads(re.search(r'let refused\s*=\s*(".*");', unsaved)[1]))
    for name in ('row', 'clean', 'saved'):
        text = re.search(r'let '+name+r'\s*=\s*(".*");', unsaved)[1]
        (work / (name+'.txt')).write_text(json.loads(text))
    surface = (src / 'tests/it/plan_surface.rs').read_text()
    source = surface.split('const SOURCE: &str =', 1)[1].split(';', 1)[0].strip()
    refused = surface.split('"app.contract",', 1)[1].split(',\n', 1)[0].strip()
    (work / 'terminal_sources.rs').write_text(
        f'const SOURCE: &str = {source};\nconst REFUSED: &str = {refused};\n')
    shutil.copyfile(oracle / 'terminal.rs', work / 'terminal.rs')
    rustc('terminal')
    if failures:
        return
    answers = run(2, 'terminal', ['./terminal']).splitlines()
    tests = (repo / 'shared/terminal_compile_test.lsrk').read_text()
    encoded = re.search(r'let data=b"([^"]+)"', tests)[1]
    expected = [encoded]
    for line, col, end in re.findall(r'CliSpan\(line: (\d+),col: (\d+),end_col: (\d+),source_id: 0', tests):
        expected.append(f'terminal terminal-length 0 {line} {col} {end}')
    if answers != expected or len(answers) != 3:
        failures.append('Terminal plan or diagnostics differ from Rust')
    evidence['terminal_plan_bytes'] = len(encoded) // 4
    evidence['terminal_refusals'] = len(answers) - 1
    shutil.copyfile(oracle / 'harvest.rs', work / 'harvest.rs')
    rustc('harvest')
    if failures:
        return
    text = run(2, 'harvest', ['./harvest'])
    if (oracle / 'vectors.tsv').read_text() != text:
        failures.append('Rust answers differ from committed vectors')
    evidence['vectors'] = len(text.splitlines())
    assert evidence['vectors'] > 0


def lit(value):
    if value == '-':
        return 'b""'
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(value))+'"'


def replay():
    s = (oracle / 'protocol.lsrk').read_text()
    cap = (oracle / 'cap.lsrk').read_text()
    diff = (oracle / 'diff.lsrk').read_text()
    for i, row in enumerate(csv.reader((oracle / 'vectors.tsv').open(), delimiter='\t')):
        kind, *args, want = row
        if kind == 'diff':
            diff += f'\npub fn test_cli_diff_{i}() -> bool:\n\tfacets no_gc, fuel\n'
            diff += f'\treturn cli_diff_replay(path: {lit(args[0])}, a: {lit(args[1])}, b: {lit(args[2])}, expected: {lit(want)})\n'
            continue
        if kind == 'cap':
            cap += f'\npub fn test_cli_cap_{i}() -> bool:\n\tfacets no_gc, fuel\n'
            cap += f'\treturn cli_cap_replay(buf: {lit(args[0])}, packed: {lit(args[1])}, expected: {lit(want)})\n'
            continue
        s += f'\npub fn test_cli_{kind}_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        s += '\tvar dst: FixedArray[u8, 1024]=fixed_new()\n'
        if kind == 'quote':
            line, col, end, text = args
            call = f'cli_quoted(s: {lit(text)}, line: {line}, col: {col}, end_col: {end}'
        elif kind == 'excerpt':
            phase, line, col, end, text = args
            present = 'true' if int(phase) else 'false'
            call = f'cli_excerpt(has_file: {present}, line: {line}, col: {col}, end_col: {end}, phase: {phase}, text: {lit(text)}'
        else:
            raise ValueError(kind)
        s += f'\tif {call}, edit dst: dst.as_mut_slice())!={len(want)//2}: return false\n'
        s += f'\treturn cli_expected(got: dst.as_slice(), expected: {lit(want)})\n'
    for module, source in [('excerpt', s), ('cap', cap), ('diff', diff)]:
        path = module+'_test.lsrk'
        (work / path).write_text(source)
        run(2, 'replay_'+module, [laser, 'test', path])
        if evidence['rungs']['2'][-1].get('passed') != source.count('pub fn test_cli_'):
            failures.append('incomplete replay for '+module)


def mutate():
    # Keep every change isolated. Separate directories allow two independent tests.
    def check(row):
        key, module, old, new = row
        stage = work / ('fault_'+key)
        stage.mkdir(exist_ok=True)
        for file in ('shared', 'fields', 'number', 'text', module+'_test'):
            shutil.copyfile(work / (file+'.lsrk'), stage / (file+'.lsrk'))
        source = work / (module+'.lsrk')
        body = source.read_text()
        assert body.count(old) == 1, key
        (stage / source.name).write_text(body.replace(old, new))
        run(2, 'reject_'+key, [laser, 'test', module+'_test.lsrk'], cwd=stage, mutant=True)

    rows = list(csv.reader((oracle / 'mutations.tsv').open(), delimiter='\t'))
    assert len({r[0] for r in rows}) == len(rows)
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(check, rows))


def audit():
    root = work / 'audit'
    root.mkdir(exist_ok=True)
    for name in ('shared', 'fields', 'number', 'text', 'cap', 'excerpt', 'diff',
                 'cap_test', 'excerpt_test', 'diff_test'):
        shutil.copyfile(work / (name+'.lsrk'), root / (name+'.lsrk'))
    with (repo / 'mutation-survivors.tsv').open() as stream:
        known = {tuple(row[:4]) for row in list(csv.reader(stream, delimiter='\t'))[1:] if row[4]}
    seen = set()
    for module in ('cap', 'excerpt', 'diff'):
        import samples
        path, _, entry = samples.sample(module,root,oracle,run,evidence,clean,audit=True)
        with path.open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t'))
        entry['seeded'] = len(rows)
        entry['refused_count'] = sum(r['result']=='refused' for r in rows)
        entry['timeouts'] = [r for r in rows if r['result']=='timeout']
        entry['survivors'] = [r for r in rows if r['result']=='SURVIVED']
        seen.update((r['file'],r['line'],r['was'],r['became']) for r in entry['survivors'])
        if len(rows) != 40 or entry['refused_count']+len(entry['survivors']) != 40:
            failures.append('incomplete mutation audit for '+module)
        elif {r for r in seen if r[0]==module+'.lsrk'} == {r for r in known if r[0]==module+'.lsrk'}:
            samples.retain(path,entry,evidence)
        print(module, entry['refused_count'], 'refused,', len(entry['timeouts']), 'timeout,',
              len(entry['survivors']), 'survived')
    for fault in sorted(seen-known):
        failures.append('unexplained survivor '+str(fault))
    for fault in sorted(known-seen):
        failures.append('stale survivor rationale '+str(fault))


def wasm():
    order = ['shared', 'fields', 'text', 'number', 'excerpt', 'cap', 'diff']
    source = ''.join((work / (name+'.lsrk')).read_text() + '\n' for name in order)
    joined = re.sub('^from .*\n', '', source, flags=re.MULTILINE)
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)', joined, re.M)
    assert len(set(names)) == len(names)
    (work / 'render.lsrk').write_text(joined)
    exports = ['cli_quoted', 'cli_excerpt', 'cli_cap_diagnostics', 'cli_unified']
    args = [arg for name in exports for arg in ('--wasm-export', 'laser_'+name)]
    run(1, 'wasm_build', [laser, 'build', 'render.lsrk', '--lean', '--release',
                          '--target=wasm32', *args, '-o', 'render.wasm'])
    if 'wasm_build' not in failures:
        result = run(2, 'wasm', ['node', oracle / 'wasm.js', 'render.wasm', oracle / 'vectors.tsv'])
        if match := re.search('Wasm vectors (\\d+)', result):
            evidence['rungs']['2'][-1]['vectors'] = int(match[1])


def sweep():
    shutil.copyfile(oracle / 'sweep.rs', work / 'sweep.rs')
    for module in ('diff', 'excerpt'):
        shutil.copyfile(oracle / 'adapter' / (module+'.rs'), work / (module+'_adapter.rs'))
    # Inject early returns only in a separate test copy, never in the integration adapter.
    entries = ['excerpt', 'excerpt_with', 'quoted', 'cap_diagnostics', 'unified']
    for module in ('diff', 'excerpt'):
        source = (work / (module+'_adapter.rs')).read_text().replace('#[cfg(test)]\nfn quoted', 'pub fn quoted')
        for entry in entries:
            if 'fn '+entry+'(' not in source:
                continue
            start = source.index('{', source.index('fn '+entry+'('))+1
            guard = 'if crate::skip("'+entry+'") { return Default::default(); }'
            source = source[:start]+guard+source[start:]
        (work / (module+'_fault.rs')).write_text(source)
    rustc('sweep', '-L', 'native='+str(work), '-l', 'static=excerpt', '-l', 'static=diff', '-l', 'static=cap')
    if 'compile_sweep' in failures:
        return
    run(2, 'adapter_control', ['./sweep', 'control'])
    for entry in entries:
        run(2, 'bypass_'+entry, ['./sweep', entry], bypass=entry)
    result = run(2, 'sweep', ['./sweep'])
    match = re.search(r'^seed (\w+) generated (\d+) invalid (\d+)$', result, re.M)
    if not match or int(match[2]) < 1_000_000 or int(match[3]) == 0:
        failures.append('missing generated render comparisons')
    else:
        evidence['rungs']['2'][-1].update(seed=match[1], per_entry=int(match[2]), invalid_utf8=int(match[3]))
    if match := re.search(r'^sweep (\d+) (\d+) (\d+)$', result, re.M):
        evidence['rungs']['2'][-1].update(documents=int(match[1]), paths=int(match[2]), scalars=int(match[3]))
    else:
        failures.append('missing sweep counts')


def summarize(text):
    counts = re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', text, re.M)
    failures = sorted(re.findall(r'^test (.*?) \.\.\. FAILED$', text, re.M))
    total = (sum(map(int, col)) for col in zip(*counts))
    return dict(zip(('passed', 'failed', 'ignored'), total)), failures


def current_paths():
    # A dependency can change during the long group audits. In particular
    # the filesystem host and its generated ABI must describe the same call.
    artifacts = target/'cli-paths'
    driver = repo/'paths/oracle'
    with tempfile.TemporaryDirectory(dir=work) as fresh:
        for args, joined, built in [
            (['directory.py','join'], 'fs.lsrk', 'fs.lsrk'),
            (['local_schema.py'], 'cli_local.lsrk', 'local-schema/cli_local.lsrk'),
        ]:
            subprocess.run([sys.executable,driver/args[0],*args[1:]],cwd=fresh,check=True)
            if (Path(fresh)/joined).read_bytes() != (artifacts/built).read_bytes():
                return False
    return all((driver/'adapter/directory'/f).read_bytes()==(artifacts/'cli_fs'/f).read_bytes()
               for f in ('mod.rs','host.rs','walk.rs'))


def integration_helper(groups):
    # render/oracle/stage.py composes its adapters alongside the other
    # groups before the audit barrier. Use that exact composition for
    # the Cargo suites, including the paged functions in libwide.
    baseline = oracle / 'adapter' / 'integrate.py'
    if 'render' not in groups or not (repo/'render/oracle/stage.py').is_file():
        return baseline
    driver = work / 'driver'
    adapter = driver / 'oracle/adapter'
    for group in groups:
        if not (driver/group).samefile(repo/group):
            raise RuntimeError(f'stale render stage for {group}')
    for name in ('diff.rs', 'excerpt.rs'):
        if (repo/'render/oracle/adapter'/name).read_bytes() != (adapter/name).read_bytes():
            raise RuntimeError(f'stale render adapter {name}')
    if not (work/'libwide.a').is_file() or not (work/'abi/wide.rs').is_file():
        raise RuntimeError('missing paged render library or bindings')
    return adapter / 'integrate.py'


def integrate(groups='render'):
    evidence['integration_groups'] = groups.split(',')
    # The gallery tests use 'target' as a path component to distinguish
    # a build cache from a source directory. Keep their fixtures outside it.
    fixtures = target.parent / 'contract-fixtures'
    fixtures.mkdir(exist_ok=True)
    os.environ['TMPDIR'] = str(fixtures)
    # The binary must actually sit inside the checkout for sdk_root.rs.
    os.environ['CARGO_TARGET_DIR'] = str(work / 'tree/target')
    evidence['integration_target'] = '$WORK/tree/target'
    evidence['integration_tmpdir'] = '$CARGO_TARGET_DIR/../contract-fixtures'
    helper = integration_helper(evidence['integration_groups'])
    command = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
               '-p', 'contract', '-p', 'exact-agent-mcp', '--', '--test-threads=2']
    # Discover test identities in the pinned sources. Retain the names
    # so a missing case cannot be masked by another passing case.
    def expected(path, module):
        source=(rust/'contract/cli'/path).read_text()
        names=re.findall(r'(?m)^\s*#\[test\]\s*fn (\w+)\(',source)
        assert names, path
        return {module+'::'+name for name in names}
    required = (expected('src/excerpt.rs','excerpt::tests') | expected('src/diff.rs','diff::tests')
        | expected('tests/it/fmt.rs','fmt') | expected('tests/it/unsaved.rs','unsaved')
        | expected('../tests/origin_collections.rs','fmt::origin_collections'))
    if 'agent' in groups.split(','):
        required |= expected('tests/it/agent_manifest.rs','agent_manifest')
    if 'grants' in groups.split(','):
        required |= expected('src/grants/literals.rs','grants::literals::tests')
        required |= expected('tests/it/account_cli.rs','account_cli')
        required |= expected('tests/it/midi.rs','midi')
    if 'paths' in groups.split(','):
        required |= expected('tests/it/sdk_root.rs','sdk_root')
        required |= expected('tests/it/asset_paths.rs','asset_paths')
    evidence['required_cases']=sorted(required)
    failed = {}
    for stage, name in [('stock', 'reference_suite'), ('install', 'adapter_suite')]:
        run(3, stage, ['python3', helper, stage, groups])
        if stage in failures:
            break
        if stage == 'install':
            os.environ['RUSTDOCFLAGS'] = '-L dependency='+str(work)+' --extern cli_k='+str(work / 'libcli_k.rlib')
            if 'paths' in groups.split(','):
                os.environ['RUSTDOCFLAGS'] += ' '+shlex.join((work/'schema.args').read_text().splitlines())
            os.environ['CLI_WORK'] = str(work)
            os.environ['RUSTC_WRAPPER'] = str(helper.parent / 'compiler.py')
        output = run(3, name, command, work / 'tree')
        entry = evidence['rungs']['3'][-1]
        split = re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp', output,
                         maxsplit=1, flags=re.M)
        if len(split) != 2:
            failures.append('missing dependent suite in '+name)
            continue
        entry['contract'], failed[stage] = summarize(split[0])
        entry['exact-agent-mcp'], dep = summarize(split[1])
        entry['render'] = len(re.findall(r'^test (?:excerpt|diff)::tests::.* \.\.\. ok$', output, re.M))
        entry['fmt_direct'] = len(re.findall(r'^test fmt::\w+ \.\.\. ok$', output, re.M))
        entry['unsaved_direct'] = len(re.findall(r'^test unsaved::\w+ \.\.\. ok$', output, re.M))
        entry['fmt_unsaved'] = len(re.findall(r'^test (?:fmt|unsaved)::.* \.\.\. ok$', output, re.M))
        for module in ('sdk_root', 'asset_paths', 'resolve', 'agent_manifest', 'account_cli', 'midi', 'grants::literals::tests'):
            entry[module] = len(re.findall(r'^test '+module+r'::.* \.\.\. ok$',output,re.M))
        passed=set(re.findall(r'^test (\S+) \.\.\. ok$',output,re.M))
        entry['missing_cases']=sorted(required-passed)
        entry['failures'] = failed[stage] + dep
        if entry['missing_cases'] or not entry['exact-agent-mcp'].get('passed'):
            failures.append('missing integration tests in '+name)
        print(name, entry['contract'], entry['exact-agent-mcp'], flush=True)
    if len(failed) == 2:
        reference, adapter = set(failed['stock']), set(failed['install'])
        evidence['integration_delta'] = dict(only_in_adapter=sorted(adapter-reference),
                                             only_in_stock=sorted(reference-adapter))


def main():
    inventory()
    if suites:
        evidence['integration_groups'] = sys.argv[2].split(',')
        if 'paths' in evidence['integration_groups'] and not current_paths():
            run(3,'refresh_paths',['./paths/check.sh','--group'],repo)
            if failures or not current_paths():
                raise RuntimeError('path dependencies changed during build or failed verification')
        integrate(sys.argv[2])
        return
    prepare()
    run(2, 'rust', ['cargo', 'build', '--offline', '--locked', '--release', '-p', 'contract', '--lib', '--message-format=json'], rust)
    harvest()
    for module in ('excerpt', 'cap', 'diff'):
        run(1, 'verify_'+module, [laser, 'verify', module+'.lsrk', '--lean'])
        run(1, 'build_'+module, [laser, 'build', module+'.lsrk', '--lean', '--release', '--emit-abi', 'abi', '--static-lib', 'lib'+module+'.a'])
    if bench:
        if not failures:
            shutil.copyfile(oracle / 'bench.rs', work / 'bench.rs')
            rustc('bench', '-L', 'native='+str(work), '-l', 'static=excerpt')
            if not failures:
                print(run(2, 'bench', ['./bench']))
        return
    replay()
    if not any(k.startswith("build_") for k in failures):
        sweep()
    wasm()
    if not failures:
        from audit_gate import before_audit
        before_audit()
    mutate()
    audit()
    if not group_only and not any(k.startswith("build_") for k in failures):
        integrate()


try:
    main()
except Exception as error:
    failures.append(clean(str(error)))
    raise
finally:
    if pin('compiler-pin', 'LASER_PIN', Path(laser).resolve().parent) != evidence['compiler_pin']:
        failures.append('compiler pin changed during check')
    if not bench:
        save()
    print('failures', failures)
if failures:
    raise SystemExit(1)
