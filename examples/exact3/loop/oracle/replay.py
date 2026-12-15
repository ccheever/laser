"""Generate K tests from recorded answers. All arrays are sized from this batch."""
import json
from pathlib import Path
import struct
import sys


def literal(data):
    return 'b"' + ''.join('\\x%02x' % byte for byte in data) + '"'


def words(values, width):
    return literal(struct.pack('<' + str(len(values)) + ('Q' if width == 64 else 'I'), *values))


def tests(cases):
    calls = []
    sizes = dict.fromkeys(('jobs', 'names', 'active'), 1)
    for row in cases:
        tag, jobs, names, text, pending, active, extra, probes, selected = row
        assert tag == "scan"
        args = []
        for field, values in [('jobs', jobs), ('names', names), ('active', active)]:
            sizes[field] = max(sizes[field], len(values))
            args.append(f'{field}_bytes: {words(values, 32 if field == "active" else 64)}')
        args.extend([f'text: {literal(text.encode())}', f'count: {len(pending)}',
                     f'extra: {str(extra).lower()}', f'expected: {probes}'])
        calls.append('lo_probe_case(' + ', '.join(args) + ')')
    yield 'fn lo_probe_case(jobs_bytes, names_bytes, active_bytes, text: Slice[u8], count: u32, extra: bool, expected: u64) -> bool:'
    yield '\tfacets no_gc, fuel'
    for field in sizes:
        width = 32 if field == 'active' else 64
        yield f'\tvar {field}: FixedArray[u{width}, {sizes[field]}]=fixed_new()'
        yield f'\tlet n_{field}={field}_bytes.len/{width//8}'
        yield f'\tfor i in 0..<n_{field}:'
        yield f'\t\t{field}[i]={field}_bytes.read_u{width}_le(i*{width//8})'
    yield '\treturn lo_schedule_probes(jobs: jobs.as_slice().take(n_jobs), names: names.as_slice().take(n_names), text:, count:, active: active.as_slice().take(n_active), extra:)==expected'
    for i in range(0, len(calls), 12):
        yield f'pub fn test_lo_visits_{i}() -> bool:'
        yield '\tfacets no_gc, fuel'
        for call in calls[i:i+12]:
            yield f'\tif not {call}: return false'
        yield '\treturn true'


def load(paths):
    rows = {}
    for path in paths:
        for line in Path(path).read_text().splitlines():
            _, row = json.loads(line)
            rows[json.dumps(row)] = row
    if not rows:
        raise ValueError('no oracle vectors')
    return list(rows.values())


if __name__ == '__main__':
    print('\n'.join(tests(load(sys.argv[1:]))))
