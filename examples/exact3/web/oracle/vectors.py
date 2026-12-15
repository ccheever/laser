"""Generate K calls from byte vectors recorded by the linked Rust oracle."""
from pathlib import Path


def literal(data):
    return 'b"'+''.join('\\x%02x' % byte for byte in data)+'"'


def cases():
    rows = Path('oracle/vectors.tsv').read_text().splitlines()
    tests = [Path('oracle/replay.lsrk').read_text()]
    for idx, row in enumerate(rows):
        op, arg, raw, expected = row.split('\t')
        kind = int(arg) if op == 'history' else {'light': 4, 'shadow': 3, 'defaults': 5}[op]
        key = bytes.fromhex(arg) if op == 'light' else b''
        data, answer = bytes.fromhex(raw), bytes.fromhex(expected)
        assert len(answer) <= 4096
        args = f'kind: {kind}, hash: {literal(key)}, data: {literal(data)}, expected: {literal(answer)}'
        tests.append(f'pub fn test_web_vector_{idx}() -> bool:\n\tfacets fuel\n\treturn web_test_case({args})\n')
    return '\n'.join(tests)
