"""Reproduce the exact math definitions used by the dense example."""
import re
from pathlib import Path
w = Path(__file__).resolve().parents[2]
blocks = {}
for src in ('types', 'scalar', 'turn', 'vector'):
    text = (w / 'vendor/game/math' / (src + '.lsrk')).read_text()
    for block in re.split(r'\n(?=\S)', text):
        match = re.match(r'(?:pub )?(?:fn|record|const) (\w+)', block)
        if match:
            blocks[match[1]] = block.strip()
needed = set()


def use(name):
    if name in needed:
        return
    needed.add(name)
    for dependency in re.findall(r'\b(?:GM|gm_)\w+', blocks[name]):
        use(dependency)


for item in ['gm_v3_unit', 'gm_axis', 'gm_q_normalize', 'gm_q_mul']:
    use(item)
print('// Generated from vendor/game/math by oracle/dense/project.py. See vendor/game/math/libm-LICENSE.txt.')
print('// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.')
print('// Developed at SunPro, a Sun Microsystems, Inc. business.')
print('// Permission to use, copy, modify, and distribute this software is freely')
print('// granted, provided that this notice is preserved.')
for name, block in blocks.items():
    if name in needed:
        print()
        print(block.removeprefix('pub ').replace('gm_', 'gc_twins_math_').replace('GM', 'GcTwinsMath'))
