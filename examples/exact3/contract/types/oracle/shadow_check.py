from pathlib import Path
import os
import replay

MODULES=["shadows"]
def harvest(ctx):
    p=ctx.work/"shadow_ref.rs"
    p.write_text(f'#[path="{ctx.src}/shadows.rs"] mod shadows;\n')
    os.environ["CT_SHADOWS"]=str(p)
    return ["--extern",f"contract_syntax={ctx.target}/libcontract_syntax.rlib",
            "--extern",f"exact_plan={ctx.target}/libexact_plan.rlib"]

def render(rows,lit):
    tests=Path("oracle/shadow_cases.lsrk").read_text()
    for i,(op,txt,pool,*xs) in enumerate(rows):
        if i%6==0:
            if i: tests+="\treturn true\n"
            tests+=f"\npub fn test_ct_shadow_{i}() -> bool:\n\tfacets no_gc, fuel\n"
        w=lit(bytes.fromhex(pool))
        d=lit(bytes.fromhex(txt))
        want=lit(bytes.fromhex(xs.pop().removesuffix("!")))
        if op=="declare":
            tests+=f"\tif not ct_shadow_map_case(data: {d}, pool: {w}, existing: {xs[0]}, want: {want}): return false\n"
        else:
            key,comp,present=xs
            tests+=(f"\tif not ct_shadow_note_case(data: {d}, pool: {w}, name: {lit(bytes.fromhex(key))}, "
                    f"component: {lit(bytes.fromhex(comp))}, present: {present}, want: {want}): return false\n")
    return tests+"\treturn true\n"

def check(ctx):
    extras=harvest(ctx)[2:]
    replay.check(ctx,"shadows",MODULES,"shadow_mutations",render,{"declare":71,"note":49},
                 extras=extras,providers=("fields","number"))

def bench(ctx):
    args=harvest(ctx)+["--extern",f"ct_ffi={ctx.work}/libct_ffi.rlib"]
    ctx.compile_rust("shadow_bench",*args)
    ctx.summarize("shadows-8",ctx.run("./shadow_bench"),128)
    ctx.compile_rust("shadow_bench",*args,"--cfg","trace")
    print(ctx.run("./shadow_bench"),end="")
