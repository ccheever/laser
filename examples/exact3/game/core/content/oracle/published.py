"""Generate tests using the stock fixture inputs and complete outputs."""
from pathlib import Path
import sys


def literal(data):
    return 'b"' + ''.join('\\x%02x' % byte for byte in data) + '"'


def restore(lines):
    tests = []
    for line in lines:
        if not line.startswith('capture_load '):
            continue
        _, kind, n, tick, digest, save, code, *words = line.split()
        assert len(words)==10
        w = int(n)
        first = literal(w.to_bytes(4, 'little') + bytes([17])*w)
        second = literal(w.to_bytes(4, 'little') + bytes([29])*w)
        args = f'id: {kind}, save: save, first: first'
        tail = 'pending: event.as_slice(), edit storage:, edit scratch:, edit dst:'
        tests.append(f'''pub fn test_gc_content_captured_{w}() -> bool:
	facets fuel
	var event: FixedArray[u64, 3]=fixed_new()
	event[0]={tick}
	event[1]={kind}
	event[2]={digest}
	var pool: FixedArray[u8, {2*w+8}]=fixed_new()
	var temp: FixedArray[u8, {w+4}]=fixed_new()
	var result: FixedArray[u64, 10]=fixed_new()
	let storage=pool.as_mut_slice()
	let scratch=temp.as_mut_slice()
	let dst=result.as_mut_slice()
	let save={literal(bytes.fromhex(save))}
	let first={first}
	let second={second}
	if gc_content_restore_blob({args}, second: b"", {tail})!={code}: return false
	for i in 0..<10:
		if dst[i]!=0: return false
	if gc_content_restore_blob({args}, second: second, {tail})!=0: return false
	return {" and ".join(f"dst[{i}]=={x}" for i,x in enumerate(words))}
''')
    assert len(tests)==4
    return tests


if __name__ == '__main__':
    group = Path(__file__).resolve().parents[1]
    lines = [row[:-1] for row in (group/'oracle/vectors').read_text().splitlines()]
    print(''.join(restore(lines)), end='')
