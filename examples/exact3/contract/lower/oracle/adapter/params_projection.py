"""Install the params group projection and recheck all forwarded calls."""
from collections import Counter
from pathlib import Path
import re, runpy

adapter=Path(__file__).resolve().parents[2]/'params/oracle/adapter'


def install(lower,tree,overlay):
    required,helpers=runpy.run_path(str(adapter/'run.py'))['install'](lower,tree,overlay)
    modules=['params','params/rewrite','scale','motion','var_tokens']
    hits=Counter()
    for module in modules:
        body=(lower/(module+'.rs')).read_text()
        hits.update(re.findall(r'cl_ffi::(cl_\w+)\(',body))
    expected=Counter(line.split('\t')[1] for line in (adapter/'required.tsv').read_text().splitlines()
                     if line and not line.startswith('#'))
    if hits!=expected:
        raise ValueError(f'Parameter calls missing {expected-hits}, extra {hits-expected}')
    return required,helpers
