"""Replacement for retain in the scratch copy of pack.py. records stays original."""
def retain(origin, keep):
    tool = Path(os.environ['XTC_LIB']) / 'xtc-retention'
    integer = type(keep) is int
    # Saturate to the ABI range. There can be at most u32 records.
    n = min(max(keep, -(1 << 63)), (1 << 63)-1) if integer else 0
    def count(size):
        return int(subprocess.check_output([tool, 'count', 'int' if integer else 'other', str(n), str(size)]))
    if count(0) < 0:
        raise SystemExit("toolchain.retention-invalid: keep a positive number of packed commits")
    rows = records(origin)
    selected = count(len(rows))
    if not 0 <= selected <= len(rows):
        raise RuntimeError('invalid retention count')
    hashes = bytearray()
    for _, row in rows[:selected]:
        hashes.extend(row['hash'].encode('ascii'))
        for part in row['parts'].values():
            hashes.extend(part['hash'].encode('ascii'))
    for path, _ in rows[selected:]:
        path.unlink()
    for path in origin.glob('*.tar.gz'):
        tag = int(subprocess.check_output([tool,'live',str(len(hashes))],
                    input=bytes(hashes)+os.fsencode(path.name)))
        if tag == 0:
            path.unlink()
        elif tag != 1:
            raise RuntimeError('invalid retention loan')
