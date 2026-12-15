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
    sizes = dict.fromkeys(('jobs', 'names', 'rows', 'pending', 'active', 'edges'), 1)
    for row in cases:
        tag, *parts = row
        args = []

        def array(key, numbers):
            sizes[key] = max(sizes[key], len(numbers))
            args.append(f'{key}_bytes: {words(numbers, width(key))}')

        def arg(key, value):
            if isinstance(value, str):
                value = literal(value.encode())
            elif isinstance(value, bool):
                value = str(value).lower()
            args.append(f'{key}: {value}')

        if tag == 'defaults':
            args.append(f'expected: {words(parts[0],64)}')
            arg('early', parts[1])
        else:
            array('rows' if tag == 'deps' else 'jobs', parts[0])
            array('names', parts[1])
            if tag == 'scan':
                array('pending', parts[3])
                array('active', parts[4])
            arg('text', parts[2])
            if tag == 'scan':
                keys = 'extra probes selected credit remaining status checked requested'.split()
                assert len(keys)==len(parts)-5
                for key, value in zip(keys, parts[5:]):
                    arg(key, value)
            elif tag == 'deps':
                missing = isinstance(parts[3], dict)
                expected = parts[3]['prefix'] if missing else [n for group in parts[3] for n in group]
                args.append(f'expected: {words(expected,32)}')
                sizes['edges'] = max(sizes['edges'], len(parts[1]))
                arg('missing', missing)
            elif tag == 'resource':
                name, limit, slots, reserved = parts[3:]
                arg('name', name)
                arg('pooled', limit is not None)
                arg('limit', 77 if limit is None else limit)
                arg('slots', slots)
                arg('owns', reserved is not None)
                arg('reserved', 77 if reserved is None else reserved)
            else:
                raise ValueError(tag)
        calls.append(f'lo_{tag}_case(' + ', '.join(args) + ')')

    for line in Path('oracle/cases.in').read_text().splitlines():
        if '@read ' not in line:
            yield line.replace('@edges', str(sizes['edges']))
            continue
        for field in line.split()[1:]:
            w = width(field)
            yield f'\tvar buf_{field}: FixedArray[u{w}, {sizes[field]}]=fixed_new()'
            yield f'\tlet n_{field}={field}_bytes.len/{w//8}'
            yield f'\tfor i in 0..<n_{field}:'
            yield f'\t\tbuf_{field}[i]={field}_bytes.read_u{w}_le(i*{w//8})'
            yield f'\tlet {field}=buf_{field}.as_slice().take(n_{field})'
    for i in range(0, len(calls), 10):
        yield f'pub fn test_lo_schedule_{i}() -> u32:'
        yield '\tfacets no_gc, fuel'
        for n, call in enumerate(calls[i:i+10], i+1):
            yield f'\tif not {call}: return {n}'
        yield '\treturn 0'


def width(field):
    return 32 if field in ('active', 'pending') else 64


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
