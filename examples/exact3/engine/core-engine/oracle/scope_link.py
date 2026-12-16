"""Stage the snapshot group's read, derive and resource operations unchanged."""
from pathlib import Path


def source():
    code = Path('snapshot/snapshot.lsrk').read_text()
    start = code.index('@export_abi\npub fn ce_snapshot_scope_read(')
    return code[start:code.index('// A live resource takes precedence', start)]
