"""Count matching physical source lines in the partial mixed files."""
import csv, difflib, os
from pathlib import Path

root=Path(os.environ['RUST_TREE'])
overlay=Path(os.environ['d'])/'tree'
print('file\tlines\tretained\tpercent')
for row in csv.DictReader((Path(os.environ['src'])/'coverage.csv').read_text().splitlines()):
    if row['status']!='partial':
        continue
    name=row['rust_path']
    a=(root/name).read_text().splitlines()
    b=(overlay/name).read_text().splitlines()
    assert len(a)==int(row['rust_lines'])
    kept=sum(block.size for block in difflib.SequenceMatcher(None,a,b,autojunk=False).get_matching_blocks())
    print(f'{name}\t{len(a)}\t{kept}\t{100*kept/len(a):.1f}')
