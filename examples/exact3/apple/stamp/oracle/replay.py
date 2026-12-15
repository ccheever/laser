"""Join fixed inputs for portable builds. Each vector is a predicate from the Rust oracle."""
import os
from pathlib import Path
import sys
import re

root = Path(__file__).resolve().parents[1]
dest = Path(sys.argv[1])
files = ['vendor/base/text','manifest_impact']
only = os.environ.get('AST_ONLY')
with dest.open('w') as output:
    for file in files:
        src = (root / (file+'.lsrk')).read_text()
        if file=="vendor/base/text": src=src.split("// Case data")[0]
        # All imported definitions have one copy in this standalone unit.
        print(re.sub('^from .* import .*$', '', src, flags=re.M).expandtabs(2), file=output)
    if len(sys.argv)>2:
        print((root/"oracle/probes.lsrk").read_text().expandtabs(2),file=output)
        groups = {}
        for line in Path(sys.argv[2]).read_text().splitlines():
            group,check = line.split('\t')
            if not only or group == only:
                groups.setdefault(group,[]).append(check)
        assert groups
        for group, checks in groups.items():
            for i in range(0,len(checks),12):
                print(f'@export_abi\npub fn test_ast_{group}_{i}() -> bool:\n  facets fuel',file=output)
                for check in checks[i:i+12]:
                    print(f'  if not ({check}): return false',file=output)
                print('  return true', file=output)
