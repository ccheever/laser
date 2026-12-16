"""What a recorded mutation sweep of one K file was computed on.

oracle/mutate.py (the sweep's command) reads the joined K, the private
tests, the vectors and their loan minima, its helper scripts, and runs the
generated differential built from the harness sources against stock Rust.
A recorded result holds while each of these hashes and the compiler pin
are unchanged (WORKAROUNDS, mutation sweeps item 3; 31 reviews item 6).
oracle/mutations.json keeps one record per implementation file;
`check.sh` verifies them instead of sweeping again.
"""
import hashlib
from pathlib import Path

GROUPS = {
    'tests': ['oracle/private.lsrk'],
    'vectors': ['oracle/vectors.txt', 'oracle/workspace.txt'],
    'scripts': ['oracle/mutate.py', 'oracle/replay.py', 'oracle/join.py'],
    'differential': ['oracle/fuzz.rs', 'oracle/arb.rs', 'oracle/adapter/project.rs',
                     'oracle/adapter/tape.inc'],
}


def digest(read, paths):
    h = hashlib.sha256()
    for p in paths:
        data = read(p)
        if data is None:
            continue
        h.update(p.encode() + b'\0' + hashlib.sha256(data).digest())
    return h.hexdigest()


def inputs(read, listing, file, pin):
    """read(path) -> bytes or None; listing(prefix) -> sorted paths under it."""
    sources = read('sources.txt').decode().split()
    local = [s + '.lsrk' for s in sources if '/' not in s]
    out = {
        'file': digest(read, [file]),
        'local_k': digest(read, sorted(p for p in local if p != file) + ['sources.txt']),
        'vendored_k': digest(read, listing('vendor/')),
        'compiler': pin,
    }
    for name, paths in GROUPS.items():
        out[name] = digest(read, paths)
    return out


def worktree(root):
    root = Path(root)

    def read(p):
        f = root / p
        return f.read_bytes() if f.is_file() else None

    def listing(prefix):
        return sorted(str(f.relative_to(root)) for f in (root / prefix).rglob('*.lsrk'))
    return read, listing
