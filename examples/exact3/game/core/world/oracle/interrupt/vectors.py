"""Decode the one-field Count shape and keep the skipped run as a negative case."""
from pathlib import Path
import re
import struct

panics = {}
for line in Path('panic.txt').read_text().splitlines():
    n, dense, tick, before, opened, reason = line.split(' ', 5)
    assert tick == '3' and before == opened and 'panic unwound out of `tick`' in reason
    panics[int(n), int(dense)] = (int(before), int(opened), reason)
assert len(panics) == 4
source = Path('driver.lsrk').read_text()
lines = iter(Path('watch.txt').read_text().splitlines())
cases = set()
for line in lines:
    n, skipped, index, generation, rows, runs = map(int, line.split())
    assert rows == 3 and runs == (0 if skipped else 3)
    assert panics[n, 0] == panics[n, 1]
    events = []
    for _ in range(rows + runs):
        m = re.fullmatch(r'(\d+) Changed \{0: (\d+)\} \{0: (\d+)\}', next(lines))
        events.append(tuple(map(int, m.groups())))
    assert skipped or events[:rows] == events[rows:]
    words = [n, {12: 3, 1600: 100}[n], index, generation]
    for tick, before, after in events[:rows]:
        words += [tick, int(not skipped), before, after]
    binary = struct.pack('<16I2Q', *words, *panics[n, 0][:2])
    binary += panics[n, 0][2].encode()
    name = 'skipped' if skipped else 'changes'
    cases.add((n, name))
    Path(f'{name}-{n}.bin').write_bytes(binary)
    if n == 12:
        raw = ''.join('\\x%02x' % byte for byte in binary)
        source += f'''
pub fn test_gc_twin_{name}() -> bool:
	var rows: FixedArray[u32, 348]=fixed_new()
	var held: FixedArray[u32, 348]=fixed_new()
	return gc_twin_interrupt(input: b"{raw}", edit rows: rows.as_mut_slice(), edit held: held.as_mut_slice())=={7 if skipped else 0}
'''
assert len(cases) == 4
Path('interrupt_tests.lsrk').write_text(source)
