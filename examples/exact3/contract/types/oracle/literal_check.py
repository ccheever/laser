from pathlib import Path
import os
import replay

MODULES=["literals"]
COUNTS={"style":48,"digits":60,"currency":18,"distance":132}

def harvest(ctx):
    lib=(ctx.src/"lib.rs").read_text()
    start=lib.index("fn err<T>(")
    p=ctx.work/"literal_ref.rs"
    p.write_text(lib[start:lib.index("\n}",start)+2]+f'\n#[path="{ctx.src}/literals.rs"] mod literals;\n')
    os.environ["CT_LITERALS"]=str(p)

def render(rows,lit):
    tests=Path("oracle/literal_cases.lsrk").read_text()
    for n,(op,name,i,a,b,form,bits,tag,result) in enumerate(rows):
        if n%8==0:
            if n: tests+="\treturn true\n"
            tests+=f"\npub fn test_ct_lit_{n}() -> bool:\n\tfacets no_gc, fuel\n"
        code=list(COUNTS).index(op)
        tests+=(f"\tif not ct_lit_case(op: {code}, name: {lit(bytes.fromhex(name))}, i: {i}, "
                f"a: {lit(bytes.fromhex(a))}, b: {lit(bytes.fromhex(b))}, form: {form}, bits: {bits}, "
                f"tag: {tag}, expected: {lit(bytes.fromhex(result.replace('-','')))}): return false\n")
    return tests+"\treturn true\n"

def check(ctx):
    harvest(ctx)
    replay.check(ctx,"literals",MODULES,"literal_mutations",render,COUNTS,
                 providers=("fields","number"))

def bench(ctx):
    harvest(ctx)
    args=["--extern",f"contract_syntax={ctx.target}/libcontract_syntax.rlib",
          "--extern",f"ct_ffi={ctx.work}/libct_ffi.rlib"]
    ctx.compile_rust("literal_bench",*args)
    ctx.summarize("literals-8",ctx.run("./literal_bench"),512)
    ctx.compile_rust("literal_bench",*args,"--cfg","trace")
    print(ctx.run("./literal_bench"),end="")
