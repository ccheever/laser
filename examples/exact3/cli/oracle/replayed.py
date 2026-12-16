"""Match identifiers from the pinned Rust tests to both Cargo runs."""
import re

# These tests cross group boundaries. Group-only checks cannot see
# the joined binary or run the complete operation table.
files = {
    'arguments': ('process/arguments.lsrk launch/entry.lsrk', 'argument and installation'),
    'build_ios': ('process/invoke.lsrk release/build.lsrk', 'iOS plan and signing'),
    'fixtures': ('process/invoke.lsrk catalog/envelope.lsrk', 'diagnostic fixture'),
    'module': ('process/invoke.lsrk admission/module.lsrk release/push.lsrk', 'module and publication'),
    'table': ('manual/help.lsrk manual/reference.lsrk process/invoke.lsrk', 'operation table'),
    'table/authored': ('process/invoke.lsrk admission/check.lsrk', 'authored source'),
}


def compare(tree, directory):
    named = {}
    for label in ('stock', 'adapter'):
        text = (directory/f'{label}-exact-cli.log').read_text()
        group = ''
        named[label] = {}
        for line in text.splitlines():
            header = re.match(r'\s*Running (\S+)', line)
            if header:
                group = header[1]
            outcome = re.match(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', line)
            if outcome:
                named[label][group, outcome[1]] = outcome[2]
    result = {}
    for file in files:
        path = 'cli/tests/'+file+'.rs'
        body = (tree/path).read_text()
        # Include every declaration even when Rust cfg-elides the case.
        tests = re.findall(r'#\[test\]\s*(?:#\[cfg\([^\n]+\]\s*)*fn (\w+)\(', body)
        assert tests and len(tests) == body.count('#[test]'), path
        binary = 'tests/'+file.split('/')[0]+'.rs'
        prefix = 'authored::' if file == 'table/authored' else ''
        result[path] = {name: [named[label].get((binary, prefix+name))
                               for label in ('stock','adapter')] for name in tests}
    return result


def apply(rows, evidence):
    for file, (sources, topic) in files.items():
        path = 'cli/tests/'+file+'.rs'
        row = rows[path]
        cases = evidence.get(path, {})
        if not cases or any(a != b or a not in ('ok','FAILED') for a,b in cases.values()):
            continue
        if row['status'] == 'replayed' and int(row['rung']) >= 2:
            continue
        failed = sum(a == 'FAILED' for a,b in cases.values())
        note = f'All {len(cases)} {topic} tests passed with the joined adapter.'
        if failed and int(row['rung']) > 0:
            # A failed full suite cannot erase a group's independent replay.
            continue
        if failed:
            # A replayed input earns no passing rung for a failed suite.
            note = f'Both binaries ran the {topic} suite and failed {failed} of {len(cases)}. See the paired Cargo output.'
        row.update(status='replayed', k_paths=sources, rung='0' if failed else '2', notes=note)
