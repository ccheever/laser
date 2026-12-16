"""Bind each executable group to both pins before publishing the root receipt."""
from pathlib import Path
import hashlib
import json


def validate(raw: bytes, group: str, compiler: str, exact3: str, work: Path):
    record = json.loads(raw)
    actual = record.get('compiler_pin', record.get('compiler'))
    rust = record.get('exact3_pin', record.get('exact3', record.get('rust')))
    if actual != compiler:
        raise ValueError(f'{group} used compiler {actual}, expected {compiler}')
    if rust != exact3:
        raise ValueError(f'{group} used Exact3 {rust}, expected {exact3}')
    # A running process can inherit yesterday's revision even when the
    # compiler at the shared path has changed. Check both tools when given.
    laser, checker = (work/'compiler-pair').read_text().splitlines()
    for field, expected in [('compiler_sha256', laser), ('laser_sha256', laser),
                            ('binary_sha256', laser), ('lean_checker_sha256', checker)]:
        if field in record and record[field] != expected:
            raise ValueError(f'{group} recorded {field} {record[field]}, expected {expected}')


def collect(root: Path, names, compiler: str, exact3: str):
    receipts = {}
    for group in names:
        path = root / group / 'evidence.json'
        raw = path.read_bytes()
        validate(raw, group, compiler, exact3, root.parent)
        receipts[group] = {'evidence': str(path.relative_to(root)), 'sha256': hashlib.sha256(raw).hexdigest()}
    return receipts


def capture(root: Path, work: Path, group: str):
    """Use only outputs produced by this invocation of the group check."""
    start = (work / f'{group}.started').stat().st_mtime_ns
    # Some checks publish in the group. Others leave their result in the
    # private build tree. That tree belongs to just one combined run.
    source = root / group / 'evidence.json'
    if group == 'schema':
        source = work / 'schema-tree/game/core/schema/evidence.json'
    prefix = 'core_world.' if group == 'world' else group + '.'
    if group == 'history':
        prefix = 'history'
    candidates = [p for p in (work / 'cargo').glob(prefix + '*/evidence.json')
                  if p.stat().st_mtime_ns >= start]
    if not candidates and source.is_file() and source.stat().st_mtime_ns >= start:
        candidates.append(source)
    if len(candidates) != 1:
        raise ValueError(f'{group} produced {len(candidates)} fresh receipts')
    raw = candidates[0].read_bytes()
    validate(raw, group, (work/'compiler-pin').read_text().strip(),
             (work/'exact3-pin').read_text().strip(), work)
    dest = work / 'receipts' / group
    dest.mkdir(parents=True)
    (dest / 'evidence.json').write_bytes(raw)


if __name__ == '__main__':
    import sys
    capture(Path(__file__).resolve().parents[2], Path.cwd(), sys.argv[1])
