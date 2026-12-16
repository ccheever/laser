"""A correct native test result alone must not satisfy an adapter control."""
import json
import os
from pathlib import Path
import shutil
import re

def binaries(output):
    result={}
    for line in output.splitlines():
        if line.startswith("{"):
            row=json.loads(line)
            if row.get("reason")=="compiler-artifact" and row.get("executable"):
                target=row["target"]["name"]
                result["lib" if target=="exact_gpu_metal" else target]=row["executable"]
    return result

def stock(work,cargo,run,targets):
    # Use a separate copy of the exact sources without the overlay or the
    # submit observer. The private controls only add test cases. Reuse the
    # observation target directory for compiled dependencies.
    tree=work.parent/"stock-answers"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(Path(os.environ["RUST_TREE"])/"gpu",tree,ignore=shutil.ignore_patterns("target",".git"))
    res=tree/"metal/src/resources.rs"
    src=res.read_text()
    text,=re.findall(r'format!\(("(?:missing Metal variant ).*?")\)',src)
    with res.open("a") as f:
        f.write("""
#[test]
fn gm_control_reason() {
    let key = (ShaderKey([255;32]), [9u8;32]);
    assert_eq!(format!("""+text+"""), format!("missing Metal variant {:?}; fix: bake this vertex layout",key));
}
#[test]
fn gm_control_hash() {
    let mut a=FxHasher::default();
    a.write(b"Gpu"); a.write_u32(7);
    assert_eq!(a.finish(), """+str(stock_hash())+"""u64);
}
""")
    ind=tree/"metal/src/indirect.rs"
    a,b=re.findall(r'\.ok_or\(("[^"]+")\)',ind.read_text())
    with ind.open("a") as f:
        f.write(f"""
#[test]
fn gm_control_failure() {{
    assert_eq!({a}, "Metal indirect scratch size overflow");
    assert_eq!({b}, "Metal indirect clamp compute encoder allocation failed");
}}
""")
    return binaries(run(cargo(tree,*targets,"--target-dir",work.parent/"stock_target"),"stock-answers.log"))

def stock_hash():
    h=0
    for byte in [*b"Gpu",7]:
        h=(((h<<5 | h>>59)^byte)*0x517cc1b727220a95)&0xffffffffffffffff
    return h

def receipt(output,case,name):
    if case+" ... ok" not in output: raise AssertionError("failed control case "+case)
    if "GM_RETURN "+name+"\n" not in output:
        raise MissingReturn(name)

class MissingReturn(AssertionError):
    pass
