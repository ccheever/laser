"""Select a closed set of existing K declarations from byte-identical vendors."""
from pathlib import Path
import re

def select(tables, supplied=()):
    # The color group links the owner's full parser and conversions.
    # Keep the smaller values closure pinned when built on its own.
    full_color = Path("color/PROVIDERS").resolve() in [p.resolve() for p in tables]
    registry={}
    names=[]
    for table in tables:
        for line in table.read_text().splitlines():
            if not line or line.startswith("#"): continue
            if line.startswith("+"):
                names.extend(line[1:].split())
                continue
            path=table.parent/line if line.startswith("./") else Path("vendor")/line
            if full_color and path.parent==Path("vendor/color"):
                path=path.parent/"177a80bac"/path.name
            text=path.read_text()
            for match in re.finditer(r"(?m)^(?:pub )?(?:const|fn|record) (\w+)\b.*(?:\n+(?:\t.*|[ ]{4}.*))*",text):
                key=match[1]
                code=match[0]
                assert key not in registry or registry[key]==code,key
                registry[key]=code
    required=set()
    def take(key):
        if key in required or key in supplied: return
        required.add(key)
        text=registry[key]
        for token in re.findall(r'\b\w+\b',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',text)):
            if token in registry:
                take(token)
    for name in names:
        take(name)
    return "".join(code+"\n\n" for key,code in registry.items() if key in required)
