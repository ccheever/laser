from pathlib import Path
import shutil
import replay
MODULES=["records"]

def harvest(ctx):
    # Expose private entry points by appending a main in a scratch copy.
    # The original types modules and their behavior remain unchanged.
    root=ctx.work/"record_reference"
    shutil.copytree(ctx.src,root)
    for f in ["records.rs","adapter/rec_wire.rs","adapter/ty.rs"]:
        name={"records.rs":"harvest.rs","adapter/rec_wire.rs":"rec_wire.rs","adapter/ty.rs":"ct_ty.rs"}[f]
        shutil.copy(ctx.root/"oracle"/f,root/name)
    with (root/"lib.rs").open("a") as f:
        f.write("\nmod rec_wire;\nmod harvest;\nfn main(){harvest::run();}\n")
    libs=["contract_syntax","exact_num","exact_plan","exact_route","exact_stdlib"]
    ctx.run("cargo","build","--offline","--locked","--release",
            *[arg for c in libs for arg in ["-p",c.replace("_","-")]],cwd=ctx.rust)
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",root/"lib.rs",*ctx.dependencies(),
            *[v for lib in libs for v in ("--extern",f"{lib}={ctx.target}/lib{lib}.rlib")],
            "-o",ctx.work/"records",cwd=ctx.rust)
    return ctx.run("./records")

def render(rows,lit):
    text=Path("oracle/rec_cases.lsrk").read_text()
    layout={
        "field":"text raw key expected",
        "call":"name declared function result",
        "ctor":"mode data raw replies base code at expected",
        "nominal":"message source data a b c expected",
        "update":"tag declared function name display prior code expected",
    }
    for i,(op,*xs) in enumerate(rows):
        if i%6==0:
            if i: text+="\treturn true\n"
            text+=f"\npub fn test_ct_records_{i}() -> bool:\n"
        labels=layout[op].split()
        assert len(xs)==len(labels)
        for j,k in enumerate(labels):
            if k in ("text","data","raw","key","name","display","prior","replies","message","a","b","c") or (k=="expected" and op!="field"):
                xs[j]=lit(bytes.fromhex(xs[j].removesuffix("!")))
        if op=="call":
            expr=f'ct_records_is_record_call(name: {xs[0]}, declared: {xs[1]}, function: {xs[2]})!=({xs[3]}!=0)'
        else:
            args=", ".join(k+": "+v for k,v in zip(labels,xs))
            expr=f"not ct_rc_{op}({args})"
        text+=f"\tif {expr}: return false\n"
    return text+"\treturn true\n"

def check(ctx):
    replay.check(ctx,"records",MODULES,"rec_mutations",render,
                 {"ctor":100,"field":56,"call":40,"nominal":40,"update":6},
                 providers=("frame",),harvester=harvest)

def bench(ctx,args):
    s=(ctx.src/"records.rs").read_text()
    p=ctx.work/"wide.rs"
    p.write_text(s[s.index("    fn wide_record_source"):s.index("\n    }",s.index("    fn wide_record_source"))+6])
    ctx.os.environ["CT_WIDE_SOURCE"]=str(p)
    ctx.compile_rust("record_bench",*args)
    ctx.summarize("wide-128",ctx.run("./record_bench"),32)
    ctx.summarize("field-129",ctx.run("./record_bench","find"),32)
    ctx.compile_rust("record_bench",*args,"--cfg","trace")
    print(ctx.run("./record_bench"),end="")
    print(ctx.run("./record_bench","find"),end="")
