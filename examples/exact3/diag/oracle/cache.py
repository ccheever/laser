"""Encode dg_compile(16)'s output as a K byte literal."""
from pathlib import Path
import sys

def blob(data):
    return 'b"' + ''.join(chr(n) if 32 <= n <= 126 and n not in (34, 92)
                          else f'\\x{n:02x}' for n in data) + '"'

if __name__ == '__main__':
    out = 'const DG_ROWS: Slice[u8]=' + blob(Path(sys.argv[1]).read_bytes())
    print(out)
