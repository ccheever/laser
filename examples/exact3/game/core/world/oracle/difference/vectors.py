from pathlib import Path

here = Path(__file__).resolve().parent
trace = bytearray()
for line in Path('differences.txt').read_text().splitlines():
    l, r, calls, *result = line.split()
    assert calls in ('0', '1')
    if calls == '1':
        code, labels = 1, bytes(13)
    elif result == ['-']:
        code, labels = 0, bytes(13)
    else:
        assert sorted(result) == ['absent', 'present']
        code, labels = len(result[0]), ''.join(result).encode()
    trace += bytes([int(l), int(r), code]) + labels
assert len(trace) == 13*16
Path('differences.bin').write_bytes(trace)
driver = (here.parents[1]/'difference.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('difference_driver.lsrk').write_text(driver)
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('difference_tests.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_resource_differences() -> bool:
	facets no_gc, fuel
	return gc_resource_delta_replay(b"{raw}")==0
''')
