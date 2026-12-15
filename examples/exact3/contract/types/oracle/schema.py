"""Exercise every integer projection in two independent sibling consumers."""
import json
from pathlib import Path
import re

def declarations():
    schema = Path("shared.lsrk").read_text()
    rows = re.findall(r"^pub record (\w+):\n((?:\t\w+: \w+\n)+)", schema, re.M)
    assert rows and len(rows)==schema.count("pub record ")
    return [(r,re.findall(r"(\w+): (\w+)",body)) for r,body in rows]

def probe(ctx):
    rows=declarations()
    p=ctx.work/"schema_probe"
    p.mkdir()
    (p/"shared.lsrk").write_bytes(Path("shared.lsrk").read_bytes())
    imports=''.join(f'from "shared.lsrk" import {name}\n' for name,_ in rows)
    provider=imports
    app=imports+''.join(f'from "read_rows.lsrk" import ct_read_{name}\n' for name,_ in rows)
    for name,fields in rows:
        assert all(t in ("u32","u64") for _,t in fields)
        for test in [False,True]:
            start=91 if test else 17
            values=[(f,start+i+(2**32 if t=="u64" else 0)) for i,(f,t) in enumerate(fields)]
            init=", ".join(f"{f}: {n}" for f,n in values)
            body=f"\tlet row={name}({init})\n"
            for f,n in values:
                body+=f"\tif row.{f}!={n}: return false\n"
            if test:
                app+=f"\npub fn test_ct_import_{name}() -> bool:\n"+body+f"\treturn ct_read_{name}(17)\n"
            else:
                provider+=f"\npub fn ct_read_{name}(seed: u32) -> bool:\n"+body+"\treturn seed==17\n"
    imports2=""
    for name,fields in rows:
        imports2+=f'from "read_rows.lsrk" import ct_echo_{name}\n'
        provider+=f"\npub fn ct_echo_{name}(row: {name}) -> {name}:\n\treturn row\n"
        initial=f"let row={name}("
        assert app.count(initial)==1
        app=re.sub(rf"let row=({name}\(.*\))",rf"let original=\1\n\tlet row=ct_echo_{name}(original)",app)
    app=imports+imports2+app[len(imports):]
    (p/"read_rows.lsrk").write_text(provider)
    (p/"import_rows.lsrk").write_text(app)
    result=json.loads(ctx.run(ctx.laser,"test","import_rows.lsrk","--json",cwd=p))
    assert result["ok"] and result["passed"]==len(rows)
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    ctx.run(ctx.laser,"build","import_rows.lsrk","--release","--lean","--static-lib","libschema.a",cwd=p)
    ctx.run(ctx.laser,"build","import_rows.lsrk","--target=wasm32","--release","--lean","-o","schema.wasm",cwd=p)
    wasm=int(ctx.run("node",ctx.root/"oracle/wasm.js","schema.wasm",cwd=p))
    assert wasm==result["passed"]
    return dict(wasm=wasm,records=len(rows),fields=sum(len(fs) for _,fs in rows),consumers=2,
                arms=result["arms"],passed=result["passed"],names=[n for n,_ in rows])
