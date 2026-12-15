"""Prove one-sided Rust replacements are caught even with the right output."""
import json
from pathlib import Path
import subprocess
import sys
from skip import faults, rejected

out = Path(sys.argv[1])
binary = out / 'directions'
modes = ('neither', 'compress', 'decompress')
for mode in modes:
    subprocess.run([binary, mode], check=True)
controls = {}
for entry in ('delivery_loan', 'section_append'):
    for name, _ in faults(entry):
        side = 'compress' if name.endswith(':compress') else 'decompress'
        for mode in modes:
            assert rejected(binary, name, mode) == (mode != side), (name, mode)
        controls[name] = side
(out / 'directions.json').write_text(json.dumps(controls))
print(f'{len(controls)} directional LZ controls passed')
