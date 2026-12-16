"""The earlier fault batches need only the implementation they exercise."""
import importlib
from pathlib import Path

# Each new module consumes earlier declarations. None exports a symbol
# used by the earlier controllers. Test the consumers separately.
EXTRA = ('archive', 'catalog_writer', 'session_rows', 'build_record')


def vectors(oracle):
    return '\n'.join(importlib.import_module('vectors_' + name).replay(oracle) for name in EXTRA)


def original_batches(run, body, groups):
    import fault_cache
    target = run.work / 'joined.lsrk'
    assert target.read_text() == body
    prefix = body
    for name in reversed(EXTRA):
        source = Path('release', name + '.lsrk').read_text().splitlines()
        added = '\n' + '\n'.join(source[1:]) + '\n'
        assert prefix.endswith(added), name
        prefix = prefix[:-len(added)] + '\n'
    before = 'from "cli_transfers.lsrk" import XcliProviderSuccess'
    line = next(row for row in prefix.splitlines() if row.startswith(before))
    prefix = prefix.replace(line, before)
    try:
        target.write_text(prefix)
        return fault_cache.check(run, prefix, groups)
    finally:
        target.write_text(body)
