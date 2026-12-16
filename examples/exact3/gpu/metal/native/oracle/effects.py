"""Check the actual adapter bodies on the Rust recording encoders and storage."""
from pathlib import Path
import os
import re
import shutil
import sys


def sources(work):
    from overlay import overlay
    sys.path.insert(0,str(Path("../oracle").resolve()))
    tree=work/"effects"
    root=Path(os.environ["RUST_TREE"])/"gpu/metal"
    for file in ["build.rs","src/ffi.rs","src/ffi/compute.rs","src/ffi/encode.rs","src/ffi/present.rs"]:
        dest=tree/"metal"/file
        dest.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/file,dest)
    saved=dict(os.environ)
    try:
        os.environ["GM_WORK"]=str(work)
        overlay(tree)
    finally:
        os.environ.clear()
        os.environ.update(saved)
    return "\n".join((tree/"metal/src/ffi"/file).read_text() for file in ("compute.rs","encode.rs"))


def verify(work,laser,call):
    src=sources(work)
    refused=[]
    for key,edits in {
        "limits":[("bytes<=capacity-start","bytes<capacity-start"),("bytes<=4096","bytes<4096"),
                  ("job[2]=row","job[2]=row-1"),("bytes>limit","bytes>=limit")],
        "draw":[("args[1]=as_u64(count)","args[1]=as_u64(count)+1"),("shape[1]=layers","shape[1]=layers+1"),
                ("if success: return stage+1","if success: return 7")],
    }.items():
        original=(work/f"reference_{key}.rs").read_text()
        names=re.findall(r"pub\(crate\) fn (\w+)",original)
        impl={}
        for name in names:
            a=src.index("pub(crate) fn "+name+("<" if name=="compute_set_bytes" else "("))
            impl[name]=src[a:src.index("\n}",a)+2]
            assert "gm_"+key+"::" in impl[name]
        changed=(work/f"native_{key}.lsrk").read_text()
        for before,after in edits:
            assert changed.count(before)==1
            changed=changed.replace(before,after)
        source=work/"effects.lsrk"
        source.write_text(changed)
        call([laser,"build",source,"--release","--lean","--static-lib",work/"libeffects.a"],
             key+"-challenge.log")
        base=Path(f"oracle/{key}.rs").read_text().split("fn main()")[0]
        base+='mod gm_'+key+' {include!("abi/native_'+key+'.rs");}\n'
        base+="mod adapter {use super::*;\n"+"\n".join(impl.values())+"\n}\n"
        checks=Path(f"oracle/{key}_effects.rs").read_text()
        assert sorted(re.findall(r"adapter::(\w+)\(",checks))==sorted(names)
        for name in [None,*names]:
            probe=checks
            if name:
                # Run the adapter on the same input, then repeat the operation
                # with its stock implementation on a fresh recording object.
                begin=probe.index("    {",probe.index("// "+name+"\n"))
                end=probe.index("\n    }",begin)+6
                block=probe[begin:end]
                probe=probe[:begin]+block+"\n"+block.replace("adapter::","reference::")+probe[end:]
            path=work/"effects.rs"
            path.write_text(base+probe)
            call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic=effects",
                  "-o",work/"effects_probe"],f"compile-effects-{key}-{name}.log")
            out=call([work/"effects_probe"],f"effects-{key}-{name}.log",fail=bool(name))
            if name:
                assert "stock result: "+name in out,out
                refused.append(name)
    return refused
