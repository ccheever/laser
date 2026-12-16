"""Differential byte paths against the untouched audit::normalize body."""
import json
import itertools
import os
from pathlib import Path
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"normalize_vectors.jsonl"


def harvest(work):
    rust=Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs"
    text=rust.read_text()
    start=text.index("pub(super) fn normalize(")
    body=text[start:text.index("\n}",start)+2]
    prefix="""mod audit {
use std::path::{Path,PathBuf};
"""
    suffix=r'''
}
fn main() {
    use std::os::unix::ffi::OsStrExt;
    use std::io::{Read,Write};
    let mut bytes=Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut out=std::io::stdout().lock();
    for b in bytes.split(|c| *c==0) {
        let p=std::path::Path::new(std::ffi::OsStr::from_bytes(b));
        out.write_all(audit::normalize(p).as_os_str().as_bytes()).unwrap();
        out.write_all(&[0]).unwrap();
    }
}
'''
    (work/"normalize_reference.rs").write_text(prefix+body+suffix)
    subprocess.run(["rustc","--edition=2021","normalize_reference.rs","-o","normalize_reference"],
                   cwd=work,check=True)
    paths=[b"",b"/",b"//",b"..",b".",b"x",b"..a",b"..a//..",b"a./.b",b"/a/b/../c",
           b"../..//a//b/../../..",b"//a//../..//d",b"/\xff/../\x80",b"\xff/foo/..",
           b"\\..\\",b".../.../.x",b"//.../../.\x01",b"a/\n//b",b"./a/b.c/.././z",
           b"x/y//z///../../new",b"../a/../b//",b"////..",b"..//x/../y/..",b"/../../foo"]
    paths.extend(b"/".join(x) for x in itertools.product([b"",b".",b"..",b"a"], repeat=2))
    paths=list(dict.fromkeys(paths))
    result=subprocess.check_output([work/"normalize_reference"], input=b"\0".join(paths)).split(b"\0")
    assert len(result)==len(paths)+1 and result[-1]==b""
    return "".join(json.dumps([before.hex(), after.hex()])+"\n" for before,after in zip(paths,result))


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        raw,want=map(bytes.fromhex,json.loads(line))
        n=len(raw)
        prefix=f'at_audit_normalize(path: {literal(raw)}, edit dst: dst.as_mut_slice().take_mut('
        body=[f"pub fn test_at_normalize_{i}() -> bool:","\tfacets fuel",
              f"\tvar dst: FixedArray[u8,{n+1}]=fixed_new()", "\tdst[0]=17"]
        if n:
            body.append(f"\tif {prefix}{n-1})) != -{n} or dst[0]!=17: return false")
        body.extend([f"\tdst[{n}]=91",f"\tif {prefix}{n}))!={len(want)} or dst[{n}]!=91: return false",
                     f"\treturn dst.as_slice().eq_at(0,{literal(want)})\n"])
        yield "\n".join(body)
