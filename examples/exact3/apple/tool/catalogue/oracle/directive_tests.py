"""Record the paths emitted before the compiler audit's set insertion."""
import json
import os
from pathlib import Path
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"directive_vectors.jsonl"


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs").read_text()
    a=src.index("        for line in data.lines()")
    loop=src[a:src.index("\n        }",a)+10]
    assert loop.count("paths.insert(package.join(path))")==1
    program=r'''
use std::{path::{Path,PathBuf},io::{Read,Write},os::unix::ffi::OsStrExt};
struct Trace;
impl Trace {
    fn insert(&mut self,path:PathBuf) {
        let mut out=std::io::stdout().lock();
        out.write_all(path.as_os_str().as_bytes()).unwrap();
        out.write_all(&[0]).unwrap();
    }
}
fn main(){
    let mut data=String::new();
    std::io::stdin().read_to_string(&mut data).unwrap();
    let package=Path::new("");
    let mut paths=Trace;
'''+loop+"\n}\n"
    (work/"directive_reference.rs").write_text(program)
    subprocess.run(["rustc","--edition=2021","directive_reference.rs","-o","directive_reference"],
                   cwd=work,check=True)
    a="cargo:rerun-if-changed="
    b="cargo::rerun-if-changed="
    rows=[]
    for data in ["","\r","\n","\r\n","x\r\n","\r\n\n",a,b,a[:-1],b[:-1],a+"x",b+"a\r",
                 b+"配置.rs",a+"a b/c\n",a+"x=y\r\n"+b+"q\n",b+"/root/a\n"+a+"./x/../q",
                 a+"x\n"+b+"x\n"+a+"x", " "+a+"x\nxcargo::rerun-if-changed=z",
                 "cargo::rerun-if-env-changed=x\n"+a+"x\r\r\n"+b+"\n",
                 "\n\n"+a+"🌱/a\n"+b+"b/c\n\n", "cargo:::rerun-if-changed=abc\n"+b+"../.."]:
        result=subprocess.check_output([work/"directive_reference"],input=data.encode()).split(b"\0")
        assert result.pop()==b""
        rows.append([data,[p.decode() for p in result]])
    return "".join(json.dumps(row)+"\n" for row in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        raw,paths=json.loads(line)
        n=len(paths)*2
        call="at_audit_directives(data:, edit ranges: spans.as_mut_slice().take_mut("
        b=[f"pub fn test_at_audit_directives_{i}() -> bool:","\tfacets fuel",
           f"\tlet data={literal(raw.encode())}",f"\tvar spans: FixedArray[u32,{n+1}]=fixed_new()"]
        if n:
            b.extend([f"\tfor cap in 0..<{n}:","\t\tspans[cap]=4294967295",
                      f"\t\tif {call}cap))!= -{n} or spans[cap]!=4294967295: return false"])
        b.extend([f"\tspans[{n}]=4294967295",
                  f"\tif {call}{n}))!={n} or spans[{n}]!=4294967295: return false"])
        for j,path in enumerate(paths):
            start=2*j
            if j: b.append(f"\tif spans[{start}]<=spans[{start-1}]: return false")
            b.extend([f"\tif spans[{start+1}]>data.len or spans[{start+1}]<spans[{start}]: return false",
                      f"\tif spans[{start+1}]-spans[{start}]!={len(path.encode())}: return false",
                      f"\tif not data.eq_at(spans[{start}],{literal(path.encode())}): return false"])
        b.append("\treturn true\n")
        yield "\n".join(b)
