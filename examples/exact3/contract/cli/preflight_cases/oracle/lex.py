"""Use the syntax group's lexical join order. No Rust inputs required."""
from pathlib import Path
import re

def join(src):
    vendor = src/"vendor"
    base = vendor/"base"
    latest = sorted((src.parents[2]/"base/snapshot").iterdir())[-1]
    files = [base/(f+".lsrk") for f in ["fields","text","radix","number"]]
    shipped = list(base.glob("*.lsrk"))
    for f in shipped:
        assert f.read_bytes()==(latest/f.name).read_bytes(), f
    print("Base", latest.name, "verified", len(shipped), "files")
    lex = vendor/"syntax/lex"
    files += [vendor/"syntax/shared.lsrk"]
    files += [lex/name for name in (lex/"sources.txt").read_text().splitlines()]
    parts = []
    for path in files:
        text = path.read_text()
        if path==base/"fields.lsrk":
            text=text.replace("pub record ","record ")
        if path==base/"number.lsrk":
            first,text=text.split("\n",1)
            assert first=='from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(re.sub(r'^\t+',lambda m:'  '*len(m[0]),text,flags=re.M))
    return '\n'.join(parts)
