"""Select a closed set of existing K declarations from byte-identical vendors."""
from pathlib import Path
import re

def select(tables):
    registry={}
    names=[]
    for table in tables:
        for line in table.read_text().splitlines():
            if not line or line.startswith("#"): continue
            if line.startswith("+"):
                names.extend(line[1:].split())
                continue
            path=Path("vendor")/line
            text=path.read_text()
            for match in re.finditer(r"(?m)^(?:pub )?(?:const|fn|record) (\w+)\b.*(?:\n+(?:\t.*|[ ]{4}.*))*",text):
                key=match[1]
                code=match[0]
                assert key not in registry or registry[key]==code,key
                registry[key]=code
    required=set()
    def take(key):
        if key in required: return
        required.add(key)
        text=registry[key]
        for token in re.findall(r'\b\w+\b',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',text)):
            if token in registry:
                take(token)
    for name in names:
        take(name)
    return "".join(code+"\n\n" for key,code in registry.items() if key in required)
