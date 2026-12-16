"""Audit the constant default values separately from the runtime bridge."""
import os
from pathlib import Path

def check(work,run):
    run('rustc','--edition=2021','-O','oracle/defaults.rs','@'+str(work/'exact_kernel_style.args'),'-o',work/'style-defaults')
    count,ids,data=run(work/'style-defaults').splitlines()
    src=Path('code/defaults.lsrk').read_text()
    assert 'WEB_MUTATION_DEFAULTS: Slice[u8]=b"'+data+'"' in src
    assert all(f'ids[{i}]={v}\n' in src for i,v in enumerate(ids.split()))
    return int(count)
