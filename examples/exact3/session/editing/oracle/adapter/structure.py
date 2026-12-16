"""Generate exhaustive borrow readers from the frozen Contract K schema."""
from pathlib import Path
import re


def structure():
    schema=Path("vendor/contract/syntax/shared.lsrk").read_text()
    shapes={name:(kind,body.strip().splitlines()) for kind,name,body in
            re.findall(r'^(record|sum) Cs(\w+):  // type \d+\n((?:  .*\n)+)',schema,re.M)}
    pending={"File"}
    seen={"Span","NameSpans"}
    output=[]
    while pending:
        ty=min(pending)
        pending.remove(ty)
        seen.add(ty)
        kind,lines=shapes[ty]
        for line in lines:
            for name in re.findall(r"[A-Z]\w*",line.partition("//")[2]):
                if name in shapes and name not in seen:
                    pending.add(name)
        if kind=="record":
            cases=[("Self",[line.strip().split(":")[0].removesuffix("_") for line in lines])]
        else:
            cases=[]
            for line in lines:
                tag,_,sig=line.strip().partition("  // ")
                fields=re.findall(r"(?:^|, )([a-z]\w*) ",sig)
                cases.append(("Self::"+tag,fields))
        output.append(f"impl EditField for {ty} {{fn emit(&self, image:&mut Image){{match self {{")
        for i,(tag,fields) in enumerate(cases):
            pattern=tag
            if fields:
                left,right=("(",")") if fields[0]=="arg0" else ("{","}")
                pattern+=left+",".join(fields)+right
            output.append(pattern+"=>{")
            if kind=="sum":
                output.append(f"image.word({i});")
            for field in fields:
                if ty=="File" and field=="names":
                    output.append("let _=names;")
                else:
                    output.append(f"{field}.emit(image);")
            output.append("},")
        output.append("}}}")
    assert len(output)>500
    template=Path("oracle/adapter/structure.rs").read_text()
    return template.replace("// Generated field readers","\n".join(output))
