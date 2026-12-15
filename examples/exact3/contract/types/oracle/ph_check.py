from pathlib import Path
import replay
MODULES=["placeholder"]

def render(rows,lit):
    text=Path("oracle/ph_cases.lsrk").read_text()
    for i,(op,data,raw,spans,status,out) in enumerate(rows):
        if i%5==0:
            if i: text+="\treturn true\n"
            text+=f"\npub fn test_ct_ph_{i}() -> bool:\n"
        args=[lit(bytes.fromhex(v.removesuffix("!"))) for v in (data,raw,spans,out)]
        text+=(f"\tif not ct_ph_case(zero: {int(op=='zero')}, data: {args[0]}, raw: {args[1]}, "
               f"spans: {args[2]}, status: {status}, want: {args[3]}): return false\n")
    return text+"\treturn true\n"

def check(ctx):
    replay.check(ctx,"placeholder",MODULES,"ph_mutations",render,
                 {"zero":32,"build":87},providers=("fields","number"),
                 extras=("--extern",f"exact_plan={ctx.target}/libexact_plan.rlib"))

def bench(ctx):
    args=["--extern",f"contract_syntax={ctx.target}/libcontract_syntax.rlib",
          "--extern",f"exact_plan={ctx.target}/libexact_plan.rlib",
          "--extern",f"ct_ffi={ctx.work}/libct_ffi.rlib"]
    ctx.compile_rust("ph_bench",*args)
    ctx.summarize("placeholders-5",ctx.run("./ph_bench"),128)
    ctx.compile_rust("ph_bench",*args,"--cfg","trace")
    print(ctx.run("./ph_bench"),end="")
