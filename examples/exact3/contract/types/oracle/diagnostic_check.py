"""Produce tests of cumulative state from the original private modules."""
from pathlib import Path
from itertools import groupby
import csv
import os
import struct
import replay

MODULES=["sink","surface_arguments"]

def render(rows,lit):
    text=Path("oracle/diagnostic_cases.lsrk").read_text()
    for group,items in groupby((r for r in rows if r[0]=="sink"),lambda r:r[1]):
        text+=f"\npub fn test_ct_errors_{group}() -> bool:\n\tfacets no_gc, fuel\n"
        text+="\tvar w: FixedArray[u32, 251]=fixed_new()\n"
        pool=bytearray()
        body=""
        for i,(_,_,op,identifier,msg,line,col,end,source,count,kind) in enumerate(items):
            at=len(pool)
            identifier,msg=map(bytes.fromhex,[identifier,msg])
            pool+=identifier+msg
            body+=(f"\tif not ct_diagnostic_case(edit w: w.as_mut_slice(), text:, op: {op}, at: {at}, "
                   f"size: {len(identifier)}, n: {len(msg)}, line: {line}, col: {col}, end: {end}, "
                   f"source: {source}, serial: {i}, count: {count}, kind: {kind}): return false\n")
        text+=f"\tlet text={lit(pool)}\n"+body+"\treturn true\n"
    text+="\npub fn test_ct_surface_trace() -> bool:\n\tfacets no_gc, fuel\n"
    text+="\tvar w: FixedArray[u32, 226]=fixed_new()\n\tvar data: FixedArray[u8, 256]=fixed_new()\n"
    sites=[]
    for i,(_,enabled,inst,line,col,end,source,args,count,answers) in enumerate(r for r in rows if r[0]=="surface"):
        key=tuple(map(int,(inst,line,col,end,source)))
        if enabled=="1" and key not in sites: sites.append(key)
        ids=[] if answers=="-" else list(map(int,answers.split(",")))
        assert len(sites)==int(count)==len(ids)
        result=b''.join(struct.pack("<6I",*key,x) for key,x in zip(sites,ids))
        text+=(f"\tif not ct_surface_case(edit w: w.as_mut_slice(), edit data: data.as_mut_slice(), "
               f"enabled: {enabled}, instance: {inst}, line: {line}, col: {col}, end: {end}, source: {source}, "
               f"id: {i}, args: {lit(bytes.fromhex(args))}, count: {count}, answers: {lit(result)}): return false\n")
    return text+"\treturn true\n"

def harvest(ctx):
    p=ctx.work/"private.rs"
    p.write_text("".join(f'#[path="{ctx.src}/{m}.rs"] mod {m};\n' for m in MODULES))
    os.environ["CT_DIAGNOSTICS"]=str(p)

def check(ctx):
    harvest(ctx)
    replay.check(ctx,"diagnostics",MODULES,"diagnostic_mutations",render,{"sink":109,"surface":27},providers=("type_rows","refusals","hole_store"))

def bench(ctx):
    harvest(ctx)
    adapter=Path("oracle/adapter")
    p=ctx.work/"observed"
    p.mkdir()
    for name in ["sink","surface_arguments","ty"]:
        body=(adapter/(name+".rs")).read_text()
        if name=="sink":
            body=body.replace("crate::surface_arguments","super::surface_arguments")
        (p/(("ct_ty" if name=="ty" else name)+".rs")).write_text(body)
    (p/"ct_store.rs").write_text((adapter/"store.rs").read_text())
    private=p/"private.rs"
    private.write_text("".join(f'#[path="{p}/{m}.rs"] mod {m};\n' for m in MODULES))
    os.environ["CT_PORTED_SINK"]=str(private)
    args=["--extern",ctx.external("contract_syntax"),
          "--extern",f"ct_ffi={ctx.work}/libct_ffi.rlib"]
    ctx.compile_rust("observations_bench",*args)
    ctx.summarize("diagnostics-24",ctx.run("./observations_bench"),128)
    ctx.compile_rust("observations_bench",*args,"--cfg","trace")
    print(ctx.run("./observations_bench"),end="")
