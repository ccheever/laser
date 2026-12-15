"""Measure unchanged implementation text in each overlaid module."""
from difflib import SequenceMatcher
from pathlib import Path
import os

def measure(old,new):
    def body(path):
        src=path.read_text().split('#[cfg(test)]',1)[0]
        return [line.strip() for line in src.splitlines()
                if line.strip() and not line.lstrip().startswith('//')]
    a=body(old)
    b=body(new)
    m=SequenceMatcher(None,a,b,autojunk=False)
    return dict(original=len(a),retained=sum(x.size for x in m.get_matching_blocks()),
                overlay=len(b))

def retained(crate):
    old=Path(os.environ['RUST_TREE'])/'apple/account-origin/src'
    return {name:measure(old/name,crate/'src'/name)
            for name in ('carrier.rs','ffi.rs','host.rs','launch.rs','startup.rs','view.rs')}
