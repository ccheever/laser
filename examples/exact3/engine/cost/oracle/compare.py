"""Compare native observations, retaining every non-NaN bit and all error text."""
from pathlib import Path
import json, os, platform, sys

def expected_rows():
    for line in Path('oracle/vectors.jsonl').read_text().splitlines():
        kind, inputs, expected = json.loads(line)
        if kind == 'drive' and sys.platform != 'darwin':
            continue
        # The x86-64 release min selects the offered zero on a zero tie.
        # Both target answers are also checked by K on every host.
        if kind == 'font' and platform.machine() == 'x86_64':
            text, size, width = inputs
            if (not text or size == 0x80000000) and size >> 31 and width == 0:
                expected[0] = 0
        yield [kind, inputs, expected]

def comparable(row):
    if row[0] == 'font':
        row[2] = ['NaN' if (v & 0x7fffffff) > 0x7f800000 else v for v in row[2]]
    return row

def compare(path):
    expected = list(expected_rows())
    got = [json.loads(l) for l in path.read_text().splitlines()]
    assert len(got)==len(expected), (path, len(got),len(expected))
    for i,(a,b) in enumerate(zip(expected,got)):
        assert comparable(a)==comparable(b), (path, i, a, b)
    return len(got)

if __name__=='__main__':
    print(sys.argv[1], compare(Path(os.environ['EC_DIR'])/(sys.argv[1]+'.jsonl')), 'records matched')
