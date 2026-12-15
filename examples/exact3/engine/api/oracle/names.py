"""Read the real enum helper and evaluate the stock cfg match for every mask."""
import json
import os
from pathlib import Path
import re
import subprocess
s=Path(os.environ['EA_BUILD'])
tests=Path(os.environ['RUST_TREE'])/'engine/api/tests/completions'
cfg=re.search(r'^pub fn configuration\(\).*?^}',(tests/'receivers.rs').read_text(),re.M|re.S)[0]
cfg=cfg.replace('configuration()','configuration(flags:u32)')
for bit,key in enumerate(['exact_typography','exact_native','exact_canvas_draw']):
    cfg=cfg.replace('cfg!('+key+')','flags & '+str(1<<bit)+' != 0')
(s/'metadata.rs').write_text('#[path='+json.dumps(str(tests/'enum_names.rs'),ensure_ascii=False)+'] mod stock;\n'+cfg)
subprocess.run(['python3','oracle/link.py','vectors.artifacts','names','names','serde','exact_engine_api','exact_scene'],check=True)
(s/'names.lsrk').write_bytes(subprocess.check_output([s/'names']))
