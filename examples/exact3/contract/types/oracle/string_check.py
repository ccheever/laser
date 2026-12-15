from pathlib import Path
import os
import replay

MODULES=["strings"]
def harvest(ctx):
    lib=(ctx.src/"lib.rs").read_text()
    start=lib.index("fn err<T>(")
    p=ctx.work/"strings_ref.rs"
    p.write_text(lib[start:lib.index("\n}",start)+2]+f'\n#[path="{ctx.src}/strings.rs"] mod strings;\n')
    os.environ["CT_STRINGS"]=str(p)
    return ["--extern",f"contract_syntax={ctx.target}/libcontract_syntax.rlib",
            "--extern",f"exact_plan={ctx.target}/libexact_plan.rlib"]

def render(rows,lit):
    text=Path("oracle/string_cases.lsrk").read_text()
    def string(x):
        return lit(bytes.fromhex(x.removesuffix("!")))
    for i,(op,*xs) in enumerate(rows):
        if i%8==0:
            if i: text+="\treturn true\n"
            text+=f"\npub fn test_ct_str_{i}() -> bool:\n"
        if op=="name":
            name,binding,result=xs
            test=f'ct_strings_is_text_call(name: {string(name)}, binding: {binding})=={("false","true")[int(result)]}'
        elif op=="base":
            test=f'ct_str_base_case(base: {string(xs[0])}, expect: {xs[1]})'
        else:
            present,argc,base,data,raw,code,at,msg=xs
            test=(f'ct_str_case(locale: {int(op=="locale")}, present: {present}, argc: {argc}, base_len: {base}, '
                  f'data: {string(data)}, raw: {string(raw)}, code: {code}, at: {at}, msg: {string(msg)})')
        text+=f"\tif not ({test}): return false\n"
    return text+"\treturn true\n"

def check(ctx):
    replay.check(ctx,"strings",MODULES,"string_mutations",render,
                 {"name":36,"base":3,"locale":90,"call":188},extras=harvest(ctx)[2:])

def bench(ctx):
    args=harvest(ctx)+["--extern",f"ct_ffi={ctx.work}/libct_ffi.rlib"]
    source=(ctx.src/"strings.rs").read_text()
    declaration=source[source.index("use std::collections::BTreeMap;"):source.index("impl Strings {")]
    p=ctx.work/"adapted_strings.rs"
    adapter=ctx.root/"oracle/adapter"
    p.write_text(declaration+(adapter/"strings.rs").read_text())
    (ctx.work/"string_wire.rs").write_text((adapter/"string_wire.rs").read_text())
    os.environ["CT_ADAPTED_STRINGS"]=str(p)
    ctx.compile_rust("string_bench",*args)
    ctx.summarize("strings-8",ctx.run("./string_bench"),128)
    ctx.compile_rust("string_bench",*args,"--cfg","trace")
    print(ctx.run("./string_bench"),end="")
