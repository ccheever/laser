from pathlib import Path

def joined():
    lines = [s for f in Path("order").read_text().splitlines() for s in Path(f).read_text().splitlines()]
    imports={}
    for line in lines:
        if line.startswith('from "'):
            name,labels=line.split(" import ")
            imports.setdefault(name,[]).extend(labels.split(", "))
    source="".join(k+" import "+", ".join(dict.fromkeys(v))+"\n" for k,v in imports.items())
    source+="\n".join(s for s in lines if not s.startswith('from "'))+"\n"
    return source
