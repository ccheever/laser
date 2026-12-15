"""Substitute bounded K arrays for the four unavailable Wasm arenas.

Derive the field order from the joined K declarations. Each array has a
length followed by record rows, one word per leaf. All operations on the
rows, including stamp updates and the dirty stack, still come from K.
"""
import re
from pathlib import Path

def storage(src, var, name, count):
    inputs=[]
    writes=[]
    fields={}
    def row(ty, path):
        block=re.search(r"(?m)^(?:pub )?record "+ty+r":\n((?:\t[^\n]+\n)+)",src)
        args=[]
        for field,typ in re.findall(r"(?m)^\t(\w+): (\w+)",block[1]):
            atom=f"{path}.{field}"
            if typ.startswith(("La","Gd")):
                local=f"field{len(inputs)}"
                inputs.append(f"let {local}={atom}")
                expr=row(typ,local)
            else:
                index=len(writes)
                fields[field]=index
                value=f"buf[start+{index}]"
                expr=f"as_{typ}({value})"
                packed=f"as_u64({atom})"
                if typ=="bool":
                    expr=f"{value}!=0"
                    packed="0"
                if typ=="f32":
                    expr=f"f32_from_bits(as_u32({value}))"
                    packed=f"as_u64(f32_to_bits({atom}))"
                writes.append(f"{value}={packed}")
                if typ=="bool":
                    writes[-1]+=f"\n\tif {atom}: {value}=1"
            args.append(f"{field}: {expr}")
        return ty+"("+", ".join(args)+")"
    result=row(name,"item")
    stride=len(writes)
    array=f"FixedArray[u64, {1+count*stride}]"
    prefix=f"gd_wasm_{var}"
    body="\n\t".join(inputs+writes)
    helpers=f"""
fn {prefix}_put(edit buf: {array}, index: u32, item: {name}) -> void:
	let start=1+index*{stride}
	{body}

fn {prefix}_push(edit buf: {array}, item: {name}) -> bool:
	let n=as_u32(buf[0])
	if n>={count}: return false
	let _={prefix}_put(edit buf:, index: n, item:)
	buf[0]=as_u64(n+1)
	return true

fn {prefix}_at(edit buf: {array}, index: u32) -> {name}:
	let start=1+index*{stride}
	return {result}
"""
    src=src.replace(f"var {var}: Arena[{name}]=arena_new(0)",f"var {var}: {array}=fixed_new()")
    if var in ("tracks","sizes"):
        src=src.replace(f", {var}:",f", edit {var}:")
    src=src.replace(f"Arena[{name}]",array)
    src=src.replace(f"{var}.push(",f"{prefix}_push(edit buf: {var}, item: ")
    src=src.replace(f"{var}.at(",f"{prefix}_at(edit buf: {var}, index: ")
    src=src.replace(f"{var}.len",f"as_u32({var}[0])")
    if var=="entries":
        src=src.replace("entries[pos]=entry","let _=gd_wasm_entries_put(edit buf: entries, index: pos, item: entry)")
    if var=="cells":
        src=src.replace("cells.pop()","cells[0]=cells[0]-1")
        def store(m):
            index,field,value=m.groups()
            return f"cells[1+{index}*{stride}+{fields[field]}]=as_u64({value})"
        src=re.sub(r"cells\[(\w+)\]\.(\w+)=(.*)",store,src)
        src=src.replace("for i in 0..<as_u32(cells[0]):","let n=as_u32(cells[0])\n\t\t\tfor i in 0..<n:")
    return src+helpers

def wasm(run,laser,work,prod,tests,private):
    raw=work/"tracks.lsrk"
    raw.write_text(prod)
    blocked=run(laser,"build",raw,"--target=wasm32","--release","--lean","-o",work/"arena.wasm",reject=True)
    assert "LaserArena" in blocked
    src=prod+"\n"+Path("oracle/replay.lsrk").read_text()+"\n"+"\n".join(t for _,t in tests)
    for var,ty,n in [("sizes","LaGridTrackSize",3),("tracks","GdTrack",4096),
                     ("entries","GdSpreadEntry",4096),("cells","GdPlanCell",4096)]:
        src=storage(src,var,ty,n)
    assert "Arena[" not in src
    src=src.replace("@export_abi\n","").replace("pub fn test_gd_", "@export_abi\npub fn test_gd_")
    src+=Path("vendor/layout/unit/wasm_runtime.lsrk").read_text()
    path=work/"bounded.lsrk"
    path.write_text(src)
    module=work/"bounded.wasm"
    run(laser,"build",path,"--release","--target=wasm32","--lean",
        "--wasm-shim","vendor/layout/unit/oracle/wasm_abi.c","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=2097152","-o",module)
    passed=int(run("node","oracle/wasm.js",module))
    assert passed==len(tests)+private
    return dict(arena_error=blocked.splitlines()[:2],fixed_storage_tests=passed,bytes=module.stat().st_size)
