"""Compare the production association swap with the pinned Rust under one monitor."""
import os
from pathlib import Path
import re


def check(work, laser, call):
    file = "src/ffi.rs"
    original = Path(os.environ["RUST_TREE"], "gpu/metal", file).read_text()
    overlay = (work/"effects/metal"/file).read_text()
    fixture = Path("oracle/host.rs").read_text().split("#[path")[0]
    fixture = fixture.replace("mod objc2 {", """mod objc2 {
    pub mod runtime {
        pub struct NSObject;
        impl NSObject { pub fn new() -> Box<u8> { Box::new(1) } }
    }""")
    fixture = fixture.replace("            VALUE.get()", """            READS.set(READS.get()+1);
            VALUE.get()""").replace("            VALUE.set(v)", """            WRITES.set(WRITES.get()+1);
            VALUE.set(v)""")
    fixture += 'mod gm_host { include!("abi/native_host.rs"); }\n'
    fixture += 'mod gm_owners { include!("abi/gm_owners.rs"); }\n'
    for label, src in [("reference",original), ("adapter",overlay)]:
        body = src[src.index("fn swap_claim("):src.index("use objc2::{AnyThread")]
        fixture += "mod "+label+" { use super::*;\n"+body+"""
    pub fn swap(l: &CAMetalLayer, a: Option<&Claim>, b: Option<&Claim>) -> bool {
        swap_claim(l, a, b)
    }
}
"""
    names = re.findall(r"(?m)^(?:pub\(super\) )?fn (\w+)\(",body)
    tests = Path("oracle/claim_checks.rs").read_text()
    assert names == re.findall(r"(?m)^fn (\w+)\(\w+: fn\(",tests)
    fixture += tests
    src = work/"gm_owners.lsrk"
    ordinary = Path("../shared/gm_owners.lsrk").read_text()
    alternate = ordinary
    for a,b in [("if layer.claim!=token:", "if layer.claim==token:"),
                ("if layer.claim!=0:", "if layer.claim==0:")]:
        assert alternate.count(a)==1
        alternate = alternate.replace(a,b)
    try:
        for key,code in [("ordinary",ordinary),("alternate",alternate)]:
            src.write_text(code)
            call([laser,"build",src,"--release","--lean","--emit-abi",work/"abi",
                  "--static-lib",work/f"libclaims_{key}.a"],f"owners-{key}.log")
    finally:
        src.write_text(ordinary)

    path = work/"claim_probe.rs"
    refused = []
    for key,control in [("ordinary",None),("alternate",None),*(("alternate",n) for n in names)]:
        body = ["fn main() {"]
        if key=="ordinary":
            body.append("    all_swaps();")
        for name in names:
            entry = "swap" if name=="swap_claim" else name
            body.append(f"    assert!({name}(reference::{entry}));")
            body.append(f"    let observed = {name}(adapter::{entry});")
            if name==control:
                body.append(f"    let observed = {name}(reference::{entry});")
            want = str(key=="ordinary").lower()
            body.append(f'    assert_eq!(observed, {want}, "stock result: {name}");')
        path.write_text(fixture+"\n".join(body+["}"]))
        label = control or key
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic=claims_"+key,
              "-lstatic=native_host","-o",work/"claim_probe"],"compile-claim-"+label+".log")
        out = call([work/"claim_probe"],"claim-"+label+".log",fail=bool(control))
        if control:
            assert "stock result: "+control in out,out
            refused.append(control)
    return refused
