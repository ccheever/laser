"""Check the actual TextureCopy overlay on a recording SDK, including alternate K."""
import os
from pathlib import Path
import shutil
import sys


def check(work, laser, call):
    shared=Path("../shared")
    sys.path.insert(0,str(shared.resolve()))
    import blits
    dest=work/"copy"
    dest.mkdir(exist_ok=True)
    for p in (shared/"rows.lsrk",*Path("../vendor/device/shared").glob("*.lsrk")):
        shutil.copyfile(p,dest/p.name)
    file="gpu/metal/src/ffi/encode.rs"
    stock=Path(os.environ["RUST_TREE"],file).read_text()
    (dest/"copy_reference.rs").write_text(blits.method(stock))
    actual=blits.method((work/"effects/metal/src/ffi/encode.rs").read_text())
    prefix=(shared/"copy.rs").read_text().split("fn main() {")[0]
    prefix+='mod gm_copy { include!("abi/gm_copy.rs"); }\n'
    prefix+="mod adapter { use super::*;\n"+actual+"}\n"
    ordinary=(shared/"gm_copy.lsrk").read_text()
    assert ordinary.count("as_u64(copy.layer)")==2
    alternate=ordinary.replace("as_u64(copy.layer)","as_u64(copy.level)")
    source=dest/"gm_copy.lsrk"
    try:
        for key,src in [("ordinary",ordinary),("alternate",alternate)]:
            source.write_text(src)
            call([laser,"build",source,"--release","--lean","--emit-abi",dest/"abi",
                  "--static-lib",dest/f"lib{key}.a"],"copy-"+key+"-build.log")
    finally:
        source.write_text(ordinary)
    main="""
fn main() {
    for args in inputs() {
        let mut expected = observe!(reference, args);
        let actual = observe!(adapter, args);
        let read = args[0] != 0;
        if ALTERNATE { expected[if read { 2 } else { 9 }] = args[4]; }
        REPLACE
        assert_eq!(actual, expected, "stock result: {}", if read { "readback" } else { "upload" });
    }
}
"""
    refused=[]
    for key,control in [("ordinary",None),("alternate",None),("alternate","upload"),("alternate","readback")]:
        code=main.replace("ALTERNATE",str(key=="alternate").lower())
        condition="read" if control=="readback" else "!read"
        replace="let actual = if "+condition+" { observe!(reference, args) } else { actual };"
        file=dest/"copy_probe.rs"
        file.write_text(prefix+code.replace("REPLACE",replace if control else ""))
        label=control or key
        call(["rustc","--edition=2024","-Awarnings",file,"-L",dest,"-lstatic="+key,
              "-o",dest/"probe"],"copy-"+label+"-compile.log")
        out=call([dest/"probe"],"copy-"+label+".log",fail=bool(control))
        if control:
            assert "stock result: "+control in out,out
            refused.append("TextureCopy::encode/"+control)
    return refused
