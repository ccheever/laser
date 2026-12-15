#!/usr/bin/env python3
"""Stage the two local, file-only fixture packages without running an installer."""
import json
import os
from pathlib import Path
import shutil
import sys

if sys.argv[1:] == ['install','--offline','--no-save']:
    cwd=Path.cwd().resolve()
    assert cwd.is_relative_to(Path(os.environ['TMPDIR']).resolve())
    packages=json.loads(Path('package.json').read_text())['dependencies']
    assert packages=={'@fixture/'+name:'file:./fixtures/'+name for name in ('location','motion')}
    for name,source in packages.items():
        shutil.copytree(source[5:],Path('node_modules')/name)
else:
    os.execv(os.environ['DT_BUN'],['bun',*sys.argv[1:]])
