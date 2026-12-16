"""Append each additional implementation's own isolated replay."""
from pathlib import Path
import runpy


def replay():
    s=runpy.run_path("oracle/frozen.py")["replay"]()
    for name in Path("sources.order").read_text().splitlines():
        p=Path("oracle/tests",name)
        if p.exists():
            s+="\n"+p.read_text()
    return s
