"""Run one kmutate copy against the appropriate fresh Rust vectors."""
import os, shutil, sys
from pathlib import Path

def read(stem):
    return Path(stem+".lsrk").read_text()+"\n"

def lead(name):
    if name in ("action","action_bits"):
        files=["vendor/base/text","lead/action_bits","lead/action","oracle/action_replay"]
        keys=["held","action"]
    elif name in ("window2d","window_storage"):
        files=["lead/window2d","lead/window_storage","lead/window2d_tests","oracle/window_trace","oracle/native",
               "oracle/window_replay"]
        keys=["bounds","traces_0","exhaustion"]
    elif name in ("column","types"):
        files=["lead/column","oracle/column_replay","lead/types_tests"]
        keys=["columns","pages"]
    elif name=="slot":
        files=["lead/slot","oracle/slot_replay","lead/slot_tests"]
        keys=["slots","slot_images"]
    elif name=="table_work":
        files=["lead/table_work","oracle/table_replay"]
        keys=["debug","release"]
    else:
        raise ValueError(name)
    blob=[]
    with (Path(os.environ["CORE_VECTORS"])/"vectors.lsrk").open() as f:
        for line in f:
            if line.startswith("const CORE_VEC_"):
                key=line.split()[1][9:].lower().rstrip(":")
                if key in keys:
                    blob.append(line)
                    if key=="traces_0":
                        blob.extend(next(f) for _ in range(3))
                if key=="traces_0":
                    break
    return "".join(map(read,files))+"".join(blob)

def storage(name):
    parts={
        "word_pool":[("word_pool","pool")],
        "shared":[("shared","pool"),("retention","retention")],
        "directory":[("directory","short_directory")],
        "ordered":[("ordered","short_ordered"),("cost","cost")],
        "wire":[("wire","wire")],
        "index":[("index","index")],
        "table":[("table","table")],
    }
    unit=""
    if name=="word_pool": unit+=read("storage/shared")
    if name=="wire": unit+=read("vendor/base/text")
    if name in ("index","table"): unit+=read("storage/directory")
    if name=="table": unit+=read("storage/index")
    unit+=read("storage/"+name)
    for stem,key in parts[name]:
        if stem!="cost": unit+=read("storage/oracle/"+stem+"_tests")
        data=(Path(os.environ["STORE_VECTORS"])/(key+".bin")).read_bytes()
        literal="".join(map(r"\x{:02x}".format,data))
        unit+=(f'const STORE_{key.upper()}: Slice[u8]=b"{literal}"\n'
               f'pub fn test_core_storage_{stem}() -> bool:\n\tfacets no_gc, fuel\n'
               f'\treturn core_replay_{stem}(STORE_{key.upper()})\n')
    return unit

target=Path(sys.argv[1])
if target.stem=="word_pool":
    sys.path.insert(0,str(Path.cwd()/"storage/oracle"))
    from paged import check_paged
    shutil.copyfile(Path(os.environ["STORE_VECTORS"])/"retention.bin","retention.bin")
    check_paged(Path.cwd(), Path.cwd()/"storage")
if target.stem=="types":
    from contract import check
    check(read("shared/style")+read("types"))
body=storage(target.stem) if target.parent.name=="storage" else lead(target.stem)
Path("audit.lsrk").write_text(read("shared/style")+read("types")+body)
laser=os.environ["LASER"]
os.execl(laser,laser,"test","audit.lsrk","--target=native64")
