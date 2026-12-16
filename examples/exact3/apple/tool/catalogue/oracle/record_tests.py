"""Obtain the dependency file path or typed failure for raw Unix artifact names."""
import json
import os
import subprocess
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"record_vectors.jsonl"


def harvest(work):
    rust=Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs"
    text=rust.read_text()
    start=text.index("fn dependency_record(")
    body=text[start:text.index("\n}",start)+2]
    prefix="""use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
"""
    suffix=r'''
fn main() {
    use std::os::unix::ffi::OsStrExt;
    use std::io::{Read,Write};
    let mut bytes=Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut out=std::io::stdout().lock();
    for b in bytes.split(|c| *c==0) {
        let p=Path::new(std::ffi::OsStr::from_bytes(b));
        match dependency_record(p) {
            Ok(p) => { out.write_all(b"+").unwrap(); out.write_all(p.as_os_str().as_bytes()).unwrap(); }
            Err(e) => { write!(out,"-{e}").unwrap(); }
        }
        out.write_all(&[0]).unwrap();
    }
}
'''
    (work/"record_reference.rs").write_text(prefix+body+suffix)
    subprocess.run(["rustc","--edition=2021","record_reference.rs","-o","record_reference"],
                   cwd=work,check=True)
    files=[b"",b"/",b"////",b"a",b"./",b"..",b"./x",b"x.a",b"/foo",b"../../..",
           b"release/deps/libx.a",b"release/deps/x",b"out/libx.a",b"/out/lib.d",b"/deps/..",
           b"deps/./x.oo.a",b".hidden",b"deps/.hidden",b"deps/.",b"out/.a.b",b"libx.so.1",
           b"deps//libx.a///",b"foo/.//out//./libxx.dylib",b"foo//bar.a/",b"deps/a",
           b"a/.//libx.a",b"abc/",b"deps/xy.",b"outx/libx.a",b"depsx/libx.a",
           b"deps/lib",b"out/li",b"out/Lib",b"out/abc",b"deps/a\xff.x",b"deps/a.\xff",
           b"x/../out/.a.a",b"\xff/abc.a",b"x/abc\xfe.a",b"build-script-build",b"deps/build-script-build",
           b"a-b-c/build-script-build",b"dir/x-/build-script-build",b"/-q/build-script-build",
           b"a-x/build-script-buildx",b"xx/build-script-builD",b"build/a-b//./build-script-build/",
           b"../a-\xff/build-script-build",b"\xff-q/build-script-build",b"/build-script-build",
           b"out/build-script-build",b"out/../build-script-build",b"deps/../..",b"deps/abc.a/.",
           b"///abc.a",b"z/..",b"x/",b"...",b".hidden.a",b"out/lib.a",b"out/lib-a","out/é".encode()]
    files.extend([b"..x",b"...x",b"dir/..x",b"dir/..foo/",b"..x/.",b"./..x",
                  b"deps/..x",b"out/..x",b"dir/..\x02",b"dir/..\xff",b".x",b"x.a",
                  b".hidden/libabc/./..././out/a-b/\xff/..\x02"])
    raw=subprocess.check_output([work/"record_reference"],input=b"\0".join(files)).split(b"\0")
    assert len(raw)==len(files)+1 and raw[-1]==b""
    errors=[b"Cargo artifact lacks its directory",b"Cargo build script lacks its unit hash",b"Cargo artifact lacks its name"]
    lines=[]
    for file,result in zip(files,raw):
        code=0 if result[0]==43 else -1-errors.index(result[1:])
        lines.append(json.dumps([file.hex(),code,result[1:].hex()]))
    return "\n".join(lines)+"\n"


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        before,code,after=json.loads(line)
        raw=bytes.fromhex(before)
        want=bytes.fromhex(after)
        call=f'at_audit_record(file: {literal(raw)}, edit dst: dst.as_mut_slice().take_mut('
        n=len(want)
        bits=[f"pub fn test_at_record_path_{i}() -> bool:","\tfacets fuel",f"\tvar dst: FixedArray[u8,{n+1}]=fixed_new()"]
        if code:
            diag=f"at_audit_record_error(code: {code}, edit dst: dst.as_mut_slice().take_mut("
            bits.extend([f"\tif {call}0)) != {code}: return false", "\tdst[0]=17",
                         f"\tif {diag}{n-1}))!={n} or dst[0]!=17: return false",
                         f"\tdst[{n}]=91",f"\tif {diag}{n}))!={n} or dst[{n}]!=91: return false",
                         f"\treturn dst.as_slice().eq_at(0,{literal(want)})\n"])
        else:
            bits.extend(["\tdst[0]=17",f"\tif {call}{n-1}))!={n} or dst[0]!=17: return false",
                         f"\tdst[{n}]=91",f"\tif {call}{n}))!={n} or dst[{n}]!=91: return false",
                         f"\treturn dst.as_slice().eq_at(0,{literal(want)})\n"])
        yield "\n".join(bits)
    yield """pub fn test_at_empty_record_error() -> bool:
\tfacets fuel
\tvar dst: FixedArray[u8,64]=fixed_new()
\treturn at_audit_record_error(code: 0, edit dst: dst.as_mut_slice())==0 and at_audit_record_error(code: -4, edit dst: dst.as_mut_slice())==0
"""
