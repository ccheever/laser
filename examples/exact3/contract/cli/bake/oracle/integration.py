"""Compare complete Rust test runs from the same unmodified fixture tree."""
import os
import re
from collections import Counter


def integrate(ev, run, root, work, target, cli, clean):
    helper = root.parent / 'oracle/adapter'
    fixtures = target.parent / 'cli-bake-fixtures'
    fixtures.mkdir(exist_ok=True)
    env = os.environ
    env.update(TMPDIR=str(fixtures), CARGO_TARGET_DIR=str(work / 'tree/target'))
    cmd = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
           '-p', 'contract', '-p', 'exact-agent-mcp', '--', '--test-threads=2']

    def suite(name):
        out = run(3, name, cmd, work / 'tree', allow=True)
        result = ev['rungs']['3'][-1]
        parts = re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',
                         out, maxsplit=1, flags=re.M)
        for key, text in zip(['contract', 'exact-agent-mcp'], parts):
            counts = re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', text, re.M)
            result[key] = dict(zip(['passed', 'failed', 'ignored'], [sum(map(int, col)) for col in zip(*counts)]))
        result['failures'] = sorted(re.findall(r'^test (.*?) \.\.\. FAILED$', out, re.M))
        passed = set(re.findall(r'^test (\S+) \.\.\. ok$', out, re.M))
        for module in ['midi', 'baked_release', 'refreshes', 'bake::tests']:
            path = cli / ('src/bake/mod.rs' if module == 'bake::tests' else f'tests/it/{module}.rs')
            expected = {module+'::'+n for n in re.findall(r'#\[test\]\s*fn (\w+)\(', path.read_text())}
            assert expected and expected <= passed.union(result['failures']), (module, expected-passed)
            result[module] = dict(passed=len(expected & passed), failed=len(expected-passed))
        assert result['exact-agent-mcp']['passed'] > 0
        assert len(result['failures']) == result['contract']['failed'] + result['exact-agent-mcp']['failed']
        excerpts = re.findall(r'^---- (?:midi|baked_release|refreshes|bake::tests)::.*? stdout ----\n.*?(?=\n\n(?:---- |failures:))',
                              out, re.M | re.S)
        result['scoped_output'] = [re.sub(r"\(\d+\) panicked", "(thread) panicked", clean(x)) for x in excerpts]
        assert result['exit'] == (101 if result['failures'] else 0), (name, result['exit'])
        assert result['contract']['passed'] > 0
        print(name, result['contract'], result['exact-agent-mcp'])
        return Counter(result['failures'])

    run(3, 'stock', ['python3', helper / 'integrate.py', 'stock', 'bake'])
    reference = suite('reference')
    run(3, 'bindings', ['rustc', '--edition=2024', '--crate-name', 'cli_k', '--crate-type', 'rlib',
                        '-O', 'bridge.rs', '-L', 'native=.', '-l', 'static=bake', '-o', 'libcli_k.rlib'])
    run(3, 'install', ['python3', root / 'oracle/adapter/install.py'])
    env.update(CLI_WORK=str(work), RUSTC_WRAPPER=str(helper / 'compiler.py'),
               RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
    adapted = suite('adapter')
    ev['integration_delta'] = dict(new=sorted((adapted-reference).elements()),
                                   removed=sorted((reference-adapted).elements()))

    # Preserve both exit codes and all failures. The comparison fails on
    # either a new failure or a missing test, even when stock is red.
    control, installed = [x for x in ev['rungs']['3'] if x['name'] in ('reference', 'adapter')]
    ev['stock_green'] = control['exit'] == 0
    if reference != adapted or any(control[k] != installed[k] for k in ('contract', 'exact-agent-mcp')):
        ev['failed_steps'].append('integration_delta')
        print(ev['integration_delta'])
