"""Check real Rust test calls across the identity, native and volume adapters."""
import hashlib
import json
import os
from pathlib import Path
import re

account = 'native::account_tests::'
next_writer = 'native::opens_tests::next_tests::'
listing = account+'staged_ancestor_reports_iteration_errors_at_either_entry'
reserved = account+'missing_ancestors_refuse_staging_names_before_publication'
unnamed = next_writer+'next_writer_refuses_an_unnamed_partition_before_waiting_on_its_parent'
reader = next_writer+'successor_head_reader_child'
stable = account+'account_collection_partition_numbers_are_stable'
expected = {
    listing: ['false [] 1', 'false [2] 4', 'false [] 1', 'false [1] 2', 'false [1, 2] 4'],
    reserved: [f"true {list(b'Account.stage')} 2"],
    unnamed: ['false [] 1'],
}
report = Path('identity/related.json')


def instrument(text, work):
    path = work/'directory-trace'
    path.mkdir(exist_ok=True)
    for p in path.iterdir():
        p.unlink()
    os.environ['FH_DIRECTORY_TRACE'] = str(path)
    for name, args, cases in [
        ('fh_foreign_entries','marked, replies',[listing]),
        ('fh_partition_forbidden','present, leaf',[reserved,unnamed]),
    ]:
        at = text.index('    Ok(out_ret)',text.index('pub fn '+name+'('))
        match = '|'.join(json.dumps(n) for n in cases)
        text = text[:at]+f'''
    let current = std::thread::current();
    if let Some(test @ ({match})) = current.name() {{
        if let Some(dir) = std::env::var_os("FH_DIRECTORY_TRACE") {{
            use std::io::Write;
            let path = std::path::Path::new(&dir).join(test.rsplit("::").next().unwrap());
            let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
            writeln!(file, "{{}} {{:?}} {{}}", {args}, out_ret).unwrap();
        }}
    }}
''' + text[at:]
    return text


def observations(work):
    result = {}
    for test in expected:
        lines = (work/'directory-trace'/test.split('::')[-1]).read_text().splitlines()
        # The reserved ancestor test first checks the ordinary final leaf.
        result[test] = [row for row in lines if test != reserved or row.endswith(' 2')]
    assert result == expected, result
    return result


def witnesses():
    # Four cases cannot reach the identity group's first operation. Their
    # runtime K calls belong to the directory, hash and volume adapters.
    base = Path(os.environ['CARGO_TARGET_DIR'])/'file_host_groups'
    checks = {
        stable: ('native','fh_partition_segment'),
        reserved: ('native','fh_partition_forbidden'),
        unnamed: ('native','fh_partition_forbidden'),
        reader: ('volume','fh_own_name'),
    }
    info = dict(inputs={},groups={})
    original = json.loads(Path('identity/evidence.json').read_text())
    for group in ('identity','native','volume'):
        evidence = Path(group,'evidence.json').read_bytes()
        other = json.loads(evidence)
        assert not other.get('failure')
        for field in ('compiler_pin','compiler_sha256','host','rustc','rust_pin'):
            assert original[field] == other[field]
        info['groups'][group] = hashlib.sha256(evidence).hexdigest()
        work = base/group/'fh'
        passed = set(re.findall(r'^test (\S+) \.\.\. ok$',(work/'exact-store-file-host.log').read_text(),re.M))
        calls = (work/'calls.txt').read_text().splitlines()
        for test,(owner,entry) in checks.items():
            if group != owner:
                continue
            assert test in passed and entry in other['rung2']['omission_rejected']
            assert entry in other['rung2']['answer_rejected']
            rows = sorted({row[len(test)+1:] for row in calls if row.startswith(test+' '+entry+' ')})
            assert rows, test
            info['inputs'][test] = rows
    assert info['inputs'][unnamed] == ['fh_partition_forbidden false x 1']
    assert 'fh_own_name x70 false' in info['inputs'][reader]
    report.write_text(json.dumps(info,indent=2,sort_keys=True)+'\n')
    return set(checks)
