from pathlib import Path
import struct
import itertools

home = Path(__file__).resolve().parents[1]


def assemble(source, rows):
    driver = source + '\n' + (home/'oracle/replay.lsrk').read_text()
    Path('driver.lsrk').write_text(driver)
    tests = [driver, (home/'tests.lsrk').read_text()]
    trace = [list(map(int, row.split())) for row in Path('trace.txt').read_text().splitlines()]
    for group, batch in itertools.groupby(trace, lambda row: row[0]):
        data = b''.join(struct.pack(f'<{len(row)-1}Q', *row[1:]) for row in batch)
        Path(f'batch{group}.bin').write_bytes(data)
        literal = ''.join('\\x%02x' % byte for byte in data)
        tests.append(f'''const GC_READ_BATCH_{group}: Slice[u8]=b"{literal}"
pub fn test_gc_read_batch_{group}() -> u32:
    facets no_gc, fuel
    return gc_read_replay(GC_READ_BATCH_{group})'''.replace('    ', '\t'))
    for i, row in enumerate(rows):
        if i % 16 == 0:
            tests.append(f'pub fn test_gc_read_clock_{i}() -> bool:')
        now, threshold, yes = row.split()
        tests.append(f'\tif gc_read_before(now: {now}, threshold: {threshold})!={["false","true"][int(yes)]}: return false')
        if i % 16 == 15 or i+1 == len(rows):
            tests.append('\treturn true')
    text = '\n'.join(tests) + '\n'
    Path('tests.lsrk').write_text(text)
    return text
