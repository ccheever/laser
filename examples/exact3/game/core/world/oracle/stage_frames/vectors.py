"""Split the four original transactions at the six stock hash calls."""
from pathlib import Path
from struct import pack

calls = [tuple(map(int, line.split())) for line in Path('stage_hashes.txt').read_text().splitlines()]
assert [c[0] for c in calls] == [0, 0, 0, 0, 1, 1]
frames = Path('stage_frames').read_bytes()
assert len(frames) == 1048 and frames[:524] == frames[524:]
events = {}
for value in Path('staging.txt').read_text().splitlines():
    if '_' in value:
        rows = events[value] = []
    else:
        rows.append(bytes.fromhex(value))
drop = events['a_commit_spawns_the_whole_batch_and_a_dropped_staging_nothing']
pair = events['rows_are_staged_apart_and_refused_by_column_with_nothing_written']
cuts = [drop[:2], drop[2:5], pair[:2], pair[2:8], pair[8:14], pair[14:]]
assert [[e[0] for e in part] for part in cuts] == [
    [0, 1], [3, 4, 6], [0, 1], [3, 4, 4, 4, 8, 6],
    [3, 7, 7, 4, 4, 5], [0, 1, 1, 1]]
data = bytearray()
for i, (tick, value) in enumerate(calls):
    trace = b''.join(cuts[i])
    data.extend(pack('<IQQ', len(trace), tick, value))
    data.extend(trace)
    if i < 2:
        data.extend(frames[i*524:(i+1)*524])
Path('stage.bin').write_bytes(data)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('frame_tests.lsrk').write_text(Path('driver.lsrk').read_text() + f'''
pub fn test_gc_stage_frames() -> bool:
	return gc_stage_frames(b"{raw}")==0
''')
