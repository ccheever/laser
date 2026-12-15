"""Turn the format, query and list_maxima observations into direct K calls.

The codec group replays decoder, validation and structure calls and the
builder group replays finish. This file replays every other observation
the three test files make: values, reader counts, the assembler, the
format digest, shapes, list maxima, SHA-256 and the query table edit.
"""
from collections import Counter, defaultdict
from pathlib import Path
import re
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
from replay import expected, literal
from source import source

# Kinds the capture writes, as in oracle/format_inputs.py.
KINDS = ['owned', 'lent', 'admitted', 'terminal', 'check_code', 'launch', 'readonly',
         'selected', 'extended', 'flat', 'encode', 'snapshot', 'validate', 'structure', 'finish',
         'conforms', 'value', 'read_value', 'count', 'jump', 'digest']
# Kinds another group's check replays from the same capture.
ELSEWHERE = {'owned': 'codec', 'lent': 'codec', 'admitted': 'codec', 'terminal': 'codec',
             'snapshot': 'codec', 'validate': 'codec', 'structure': 'codec', 'finish': 'builder'}
VALUE_ERRORS = {'BadUtf8': (11, 0), 'NonFiniteValue': (17, 0), 'ValueTooDeep': (18, 0)}
CODE_ERRORS = {'Empty': 1, 'Truncated': 2}


def observations(path):
    data = path.read_bytes()
    i = 0
    while i < len(data):
        kind = data[i]
        mask = int.from_bytes(data[i+1:i+17], 'little')
        i += 17
        fields = []
        for _ in range(3):
            n = int.from_bytes(data[i:i+4], 'little')
            i += 4
            fields.append(data[i:i+n])
            i += n
        yield KINDS[kind], mask, *fields
    assert i == len(data)


def pairs(path):
    data = path.read_bytes()
    i = 0
    out = []
    while i < len(data):
        row = []
        for _ in range(2):
            n = int.from_bytes(data[i:i+4], 'little')
            row.append(data[i+4:i+4+n])
            i += 4+n
        out.append(tuple(row))
    assert i == len(data)
    return out


def value_error(error):
    if not error:
        return 0, 0
    kind = error.split('(')[0]
    if kind in VALUE_ERRORS:
        assert '(' not in error, error
        return VALUE_ERRORS[kind]
    n = int(re.fullmatch(r'\w+\((\d+)\)', error)[1])
    return {'UnknownValueTag': 16, 'BadCount': 10, 'TrailingBytes': 12}[kind], n


def build(inputs, schema):
    """Return the K suite, the per-test ledger and the observation counts."""
    tests = []
    counts = Counter()
    ledger = {}
    blob = bytearray()

    def add(name, expr):
        tests.append(f'\npub fn test_plan_format_{name}() -> bool:\n'
                     f'\tfacets no_gc, fuel\n\treturn {expr}\n')

    for group in ('format', 'query', 'list_maxima'):
        for path in sorted((inputs/group).glob('*.bin')):
            test = path.stem
            seen = ledger.setdefault(f'{group}::{test}', defaultdict(int))
            for kind, mask, raw, out, error in observations(path):
                error = error.decode()
                if kind in ELSEWHERE:
                    seen[ELSEWHERE[kind]] += 1
                    continue
                n = counts[kind]
                counts[kind] += 1
                seen['format'] += 1
                if kind in ('value', 'read_value'):
                    tag, x = value_error(error)
                    pos = 0 if kind == 'value' else mask
                    assert (not error) == bool(out) or (not error and kind == 'value')
                    blob += struct.pack('<BIIII', kind == 'value', pos, tag, x, len(raw)) + raw
                    blob += struct.pack('<I', len(out)) + out
                elif kind == 'count':
                    tag, x = value_error(error)
                    m = int.from_bytes(out, 'little') if out else 0
                    add(f'count_{n}', f'plan_format_count(head: {literal(raw)}, size: {mask}, n: {m}, tag: {tag}, x: {x})')
                elif kind == 'jump':
                    one, two = (struct.unpack('<Q', struct.pack('<d', v))[0] for v in (1.0, 2.0))
                    add('jump', f'plan_format_jump(one: {one}, two: {two}, expected: {literal(out)})')
                elif kind == 'digest':
                    add('digest', f'plan_format_digest(expected: {int.from_bytes(out, "little")})')
                elif kind == 'conforms':
                    size = int.from_bytes(raw[:4], 'little')
                    wire, value = raw[4:4+size], raw[4+size:]
                    assert out in (b'\0', b'\1') and not error
                    add(f'conforms_{n}', f'plan_format_shape(data: {literal(wire)}, raw: {literal(value)}, ty: {mask}, expected: {str(out == b"\1").lower()})')
                elif kind == 'check_code':
                    offset, length = mask & 0xffffffff, mask >> 32
                    tag = CODE_ERRORS[error.split(' ')[0]] if error else 0
                    pc = int(re.search(r'pc: (\d+)', error)[1]) if 'pc:' in error else 0
                    add(f'check_code_{n}', f'plan_format_range(data: {literal(raw)}, offset: {offset}, len: {length}, tag: {tag}, pc: {pc})')
                else:
                    raise AssertionError((group, test, kind))
    total = counts['value'] + counts['read_value']
    tests.append(f'\nconst PLAN_FORMAT_VALUES: Slice[u8]={literal(bytes(blob))}\n'
                 f'\npub fn test_plan_format_values() -> bool:\n\tfacets no_gc, fuel\n'
                 f'\treturn plan_format_values(PLAN_FORMAT_VALUES)=={total}\n')

    # list_maxima: maxima, shapes and digests in the order the test made them.
    lm = inputs/'list_maxima'
    for i, (wire, result) in enumerate(pairs(lm/'maximum')):
        ty, m = struct.unpack('<II', result)
        add(f'maximum_{i}', f'plan_format_maximum(data: {literal(wire)}, ty: {ty}, expected: {m})')
        counts['maximum'] += 1
    for i, (wire, result) in enumerate(pairs(lm/'shape')):
        ty, = struct.unpack('<I', result[:4])
        assert result[4] in (0, 1)
        add(f'shape_{i}', f'plan_format_shape(data: {literal(wire)}, raw: {literal(result[5:])}, ty: {ty}, expected: {str(result[4] == 1).lower()})')
        counts['shape'] += 1
    for i, (wire, result) in enumerate(pairs(inputs/'format'/'arity')):
        ty, = struct.unpack('<I', result[:4])
        assert result[4] == (i == 2)
        add(f'arity_{i}', f'plan_format_shape(data: {literal(wire)}, raw: {literal(result[5:])}, ty: {ty}, expected: {str(result[4] == 1).lower()})')
        counts['arity'] += 1
    ledger['format::values_round_trip_and_conform_to_shapes']['format'] += counts['arity']
    for i, (data, digest) in enumerate(pairs(lm/'digest')):
        add(f'sha_{i}', f'plan_format_sha(data: {literal(data)}, expected: {literal(digest)})')
        counts['sha'] += 1
    for test in ('format7_byte_pin_detects_a_changed_encoding',
                 'bounded_and_plain_lists_have_distinct_ids_and_wire_compatibility'):
        ledger[f'list_maxima::{test}']['format'] += 0
    # The pinned list cases record their extras in shared files; both tests make them.
    ledger['list_maxima::*']={'format': counts['maximum']+counts['shape']+counts['sha']}

    # query: the cleared table and the invalid name.
    q = inputs/'query'
    full, ids, cleared = ((q/n).read_bytes() for n in ('query-full', 'query-ids', 'query-cleared'))
    for lent in ('false', 'true'):
        add(f'query_clear_{lent}', f'plan_format_query(data: {literal(full)}, ids: {literal(ids)}, expected: {literal(cleared)}, lent: {lent})')
        counts['query_clear'] += 1
    ledger['query::query_table_round_trips_in_owned_and_lent_plans']['format'] += 2
    raw, error = (q/'invalid-plan').read_bytes(), (q/'invalid-error').read_text()
    tag, words = expected(schema, raw, error)
    result = ' and '.join(f'words[{j}]=={w}' for j, w in enumerate(words[:9]))
    tests.append(f"""
pub fn test_plan_format_query_invalid() -> bool:
	facets no_gc, fuel
	var words: FixedArray[u64,9]=fixed_new()
	let tag=plan_codec_validation_case(data: {literal(raw)}, lent: false, edit words: words.as_mut_slice())
	return tag=={tag} and {result}
""")
    counts['query_invalid'] += 1
    ledger['query::truncated_query_rows_and_invalid_names_are_refused']['format'] += 1

    entry = ''.join(tests)
    helpers = (here/'rows.lsrk').read_text()
    validation = (here.parents[1]/'codec/oracle/validation.lsrk').read_text()
    body = source(helpers+'\n'+validation+'\n'+entry)
    return body, {k: dict(v) for k, v in ledger.items()}, dict(counts)
