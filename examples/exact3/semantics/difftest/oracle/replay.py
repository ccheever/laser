from pathlib import Path
import struct
import sys

def literal(raw):
    return 'b"' + ''.join('\\x%02x' % b for b in raw) + '"'

def rng():
    raw = Path('oracle/rng.tsv').read_text().splitlines()
    print(Path('oracle/rng_replay.lsrk').read_text())
    for i in range(0, len(raw), 128):
        b = b''.join(struct.pack('<10Q', *map(int, row.split())) for row in raw[i:i+128])
        print(f'pub fn test_dt_rng_{i}() -> u32:\n\treturn dt_rng_vector({literal(b)})')

if __name__ == '__main__':
    unit = sys.argv[1]
    print(Path('lead',unit+'.lsrk').read_text())
    globals()[unit]()
