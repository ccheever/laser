"""The library is entirely local. Only --replay appends oracle scaffolding."""
import argparse
import os
from pathlib import Path

parser=argparse.ArgumentParser()
parser.add_argument('--replay',action='store_true')
args=parser.parse_args()
s=Path(os.environ['S'])
s.mkdir(parents=True,exist_ok=True)
modules=Path('modules').read_text().split()
with (s/'schema.lsrk').open('w') as out:
    for m in modules:
        print(Path(m+'.lsrk').read_text(),file=out)
    if args.replay:
        print(Path('oracle/base_tests.lsrk').read_text(),file=out)
        print(Path('oracle/replay.lsrk').read_text(),file=out)
        rows=Path('oracle/vectors.tsv').read_text().splitlines()
        for i in range(0,len(rows),8):
            print(f'@export_abi\nfn test_sc_vector_{i}() -> bool:\n\tfacets fuel',file=out)
            for record in rows[i:i+8]:
                name,expr=record.split('\t')
                print(f'\tif not ({expr}): return false', file=out)
            print('\treturn true\n',file=out)
