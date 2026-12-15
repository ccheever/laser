"""Replay the original test inputs and assertions against the current library."""
from pathlib import Path
import re

def emit(ctx, folder):
    tests=ctx.src.parent/"tests"
    names=[]
    count=0
    for name in ("origin_collections","origin_row_fields"):
        src=(tests/(name+".rs")).read_text()
        funcs=re.findall(r"#\[test\]\s+fn (\w+)\(\)",src)
        assert len(funcs)==src.count("#[test]") and funcs
        src=src.replace("#[test]","").replace("contract_types::check","crate::harvest::check")
        src+="\nuse crate as contract_types;\npub fn replay(){\n"+"".join(f"    {fn}();\n" for fn in funcs)+"}\n"
        (folder/(name+".rs")).write_text(src)
        names.append(name)
        count+=len(funcs)
    with (folder/"harvest.rs").open("a") as f:
        for n in names:f.write(f'#[path="{n}.rs"] mod {n};\n')
        f.write('fn suites(){'+"".join(n+"::replay();" for n in names)+'}\n')
    ctx.report.setdefault("origin_tests",{}).update({n:ctx.sha(tests/(n+".rs")) for n in names},cases=count)
    path=folder/"collections.rs"
    s=path.read_text()
    if "mod bind_input;" not in s:s+='\n#[path="bind_input.rs"] mod bind_input;\n'
    if "mod binding_cases;" not in s:s+='\n#[path="binding_cases.rs"] pub(crate) mod binding_cases;\n'
    path.write_text(s)
    s=path.read_text()
    if 'mod lookup_input;' not in s:s+='\n#[path="lookup_input.rs"] mod lookup_input;\n'
    if 'mod lookup_cases;' not in s:s+='\n#[path="lookup_cases.rs"] pub(crate) mod lookup_cases;\n'
    path.write_text(s)
    for group in ["window","register","write","place"]:
        for kind in ("input","cases"):
            name=group+"_"+kind
            if f"mod {name};" not in s:s+=f'\n#[path="{name}.rs"] pub(crate) mod {name};\n'
    path.write_text(s)
