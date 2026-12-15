"""Use Cargo's actual artifacts for this target and profile, including transitive deps."""
from pathlib import Path
import json
import os
import subprocess

def artifacts(tree,crate="exact_loader"):
    cmd=["cargo","build","--offline","--locked","--release","--lib","-p","exact-loader","--message-format=json","-j","1"]
    data=subprocess.check_output(cmd,cwd=tree,text=True)
    deps=set()
    root=None
    for line in data.splitlines():
        msg=json.loads(line)
        if msg["reason"]!="compiler-artifact": continue
        for filename in msg["filenames"]:
            p=Path(filename)
            if p.suffix not in (".rlib",".so",".dylib"): continue
            deps.add(p.parent)
            if msg["target"]["name"]==crate and p.suffix==".rlib":
                root=p
    if not root or not root.is_file(): raise RuntimeError(f"Cargo produced no {crate} rlib")
    return ["--extern",f"{crate}={root}",*(f"-Ldependency={p}" for p in sorted(deps))]

def build_rs(name, deps, *flags):
    out=Path(os.environ["TMPDIR"])/name
    subprocess.run(["rustc","--edition=2021","-O","-Cpanic=abort","-Clto=thin","-Ccodegen-units=1",
                    f"oracle/{name}.rs",*deps,*flags,"-o",out],check=True)
    return out

def differential(tree, deps):
    d=Path(os.environ["TMPDIR"])
    generator=build_rs("unicode",[])
    assert subprocess.check_output([generator])==Path("tables/unicode.lsrk").read_bytes(), "Rust Debug table changed"
    cache=(tree/"loader/src/cache.rs").read_text()
    exls=(tree/"loader/src/exls.rs").read_text()
    # Only the probe needs private Rust parsers. Keep the original functions intact.
    def part(text,start,end):
        return text[text.index(start):text.index(end,text.index(start))]
    private=part(cache,'#[derive(Clone, Copy, Default)]\npub(crate) struct Directives','pub(crate) struct Cache')
    private+=cache[cache.index('fn parse_delta_seconds_ms'):]
    private+=part(exls,'pub(crate) fn is_allowed_url','fn is_forbidden_header')
    (d/'private.inc').write_text(private)
    wire=Path('oracle/adapter/exls.rs').read_text()
    (d/'wire.inc').write_text("use crate::k::*;\n"+part(wire,'pub fn sha256_bytes','pub fn encode_for_plan'))
    binary=build_rs("parsers",deps,"-L",f"native={d}","-lstatic=loader")
    result=json.loads(subprocess.check_output([binary]))
    assert min(result["cases"])>=1_000_000
    print("Generated parser differential",result,flush=True)
    return result

if __name__=="__main__":
    tree=Path(os.environ["RUST_TREE"])
    differential(tree,artifacts(tree))
