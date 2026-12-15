"""Keep the source snapshot byte-identical and isolate compiler-specific K."""
from pathlib import Path
import os

def number(src):
    if not os.environ['K_PIN'].startswith('91ed8193'): return src
    a=src.index('fn base_scale10(')
    b=src.index('fn base_shift(',a)
    assert 'let rem=exponent%9' in src[a:b]
    return src[:a]+Path('compat/scale.lsrk').read_text()+src[b:]

def stage(work):
    path=work/'number.lsrk'
    body=path.read_text()
    updated=number(body)
    if updated!=body:
        path.write_text(updated)
        return 'compat/scale.lsrk'
    return 'original'
