"""Project constant bytes only. Shared by the benchmark and integration."""
from pathlib import Path
import ast, json, re

src = Path(__file__).resolve().parent.parent.parent
# Static Rust references require a const projection of K ROM. No function
# result, including the compiler identity, is precomputed by this step.
def rom(name):
    for path in ["style_table", "error"]:
        s=(src/"foundation"/(path+".lsrk")).read_text()
        match=re.search(r"^const "+name+r": Slice\[u8\]=(.*)$",s,re.M)
        if match:
            return ast.literal_eval(match[1])
    raise ValueError(name)

def string(data):
    return json.dumps(data.decode(),ensure_ascii=False)

def tables():
    s="/// Static vocabulary in K declaration order.\npub const STYLE_NAMES: &[(&str,&str,AttrTarget)] = &[\n"
    buf=rom("CL_STYLE_NAMES_STYLE_NAMES")
    while buf:
        n,p,tag,count=buf[:4]
        ids=buf[4:4+count]
        buf=buf[4+count:]
        name,origin=buf[:n],buf[n:n+p]
        buf=buf[n+p:]
        kind={0:"Styles(&["+", ".join(f"StyleId::ALL[{i}]" for i in ids)+"])",4:"Flex",5:"Shorthand"}[tag]
        s+=f"    ({string(name)}, {string(origin)}, AttrTarget::{kind}),\n"
    s+="];\n/// Static old and new spelling pairs.\npub const RENAMED_TOKENS: &[(&str,&str)] = &[\n"
    buf=rom("CL_STYLE_NAMES_RENAMED_TOKENS")
    while buf:
        a,b=buf[:2]
        s+=f"    ({string(buf[2:2+a])}, {string(buf[2+a:2+a+b])}),\n"
        buf=buf[2+a+b:]
    return s+"];\n"
