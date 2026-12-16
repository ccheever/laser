"""Build the public import client from checked-in test code and stock answers."""
from pathlib import Path

def tests(key):
    here=Path(__file__).resolve().parent
    text=(here/(key+'_tests.lsrk')).read_text()
    if key=='paint':
        for i,raw in enumerate((here/'paint.txt').read_text().splitlines()):
            arg=''.join('\\x%02x'%b for b in bytes.fromhex(raw))
            text+=f'\n@export_abi\npub fn test_paint_stock_{i}() -> bool:\n\tfacets fuel\n\treturn ks_pc_check(b"{arg}")\n'
    return text
