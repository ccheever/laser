"""Focused replay for newly separated declaration operations."""
import sys
from pathlib import Path
from native import join,work
from sweep import wasm
def ownership():
    return "".join(p.read_text() for p in sorted(Path("oracle").glob("own_*.lsrk")))
if __name__=="__main__":
    sys.argv.append("small")
    wasm(join(work,False)+ownership())
