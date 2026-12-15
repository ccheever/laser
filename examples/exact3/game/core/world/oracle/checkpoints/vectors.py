"""Use Rust's observed checkpoint and tick order, including both fault streams."""
from pathlib import Path
import struct

code = Path('driver.lsrk').read_text()
cases = []
for ticks, every in [(8, 1), (600, 50)]:
    for mode in ('ordinary', 'short', 'lent'):
        streams = {}
        action = 0
        for line in Path(f'trace-{ticks}-{mode}.txt').read_text().splitlines():
            op, *values = line.split()
            if op in ('hold', 'restore'):
                assert not action
                action = 1 if op == 'hold' else 2
                continue
            assert op == 'tick'
            n, tick, ordinary, dense = map(int, values)
            streams.setdefault(n, []).append((action, tick, ordinary, dense))
            action = 0
        for n, items in streams.items():
            case = f'{ticks}-{n}-{mode}'
            mismatch = [t for _, t, a, b in items if a != b]
            expected = 0
            if mode == 'ordinary':
                assert not mismatch and len(items) == ticks + every
            else:
                assert mismatch == [0 if mode == 'short' else ticks*3//4-every]
                expected = 100 + mismatch[0]
            raw = struct.pack('<6I', n, ticks, every, len(items), n == 1600, n == 1600)
            raw += b''.join(struct.pack('<IIQ', a, t, b) for a, t, _, b in items)
            Path(case+'.bin').write_bytes(raw)
            rows = n*9+240
            held = (rows+5)*(ticks//every)
            cases.append(f'{case} {rows} {held} {expected}')
            if ticks == 8:
                escaped = ''.join('\\x%02x' % byte for byte in raw)
                code += f'''
pub fn test_gc_rewind_{mode}() -> bool:
	facets fuel
	var rows: FixedArray[u32, {rows}]=fixed_new()
	var held: FixedArray[u32, {held}]=fixed_new()
	return gc_twin_history(input: b"{escaped}", edit rows: rows.as_mut_slice(), edit held: held.as_mut_slice())=={expected}
'''
assert len(cases) == 8
Path('cases.txt').write_text('\n'.join(cases)+'\n')
Path('history_tests.lsrk').write_text(code)
