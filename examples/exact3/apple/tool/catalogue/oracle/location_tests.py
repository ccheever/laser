"""Reference Unix operations used to resolve audit paths."""
import json
import os
from pathlib import Path
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"location_vectors.jsonl"


def harvest(work):
    source=Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs"
    pinned=source.read_text()
    for term in ['out_dir.with_file_name("run").join("stdout")',
                 'out_dir.with_file_name("output")','paths.insert(base.join(path))']:
        assert term in pinned
    program=r'''
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::io::{Read,Write};
fn main() {
    let mut bytes=Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut out=std::io::stdout().lock();
    for pair in bytes.split(|c| *c==0).collect::<Vec<_>>().chunks_exact(2) {
        let base=Path::new(std::ffi::OsStr::from_bytes(pair[0]));
        let path=Path::new(std::ffi::OsStr::from_bytes(pair[1]));
        let out_dir=base;
        for item in [Some(base.join(path)),base.parent().map(Path::to_path_buf),
                     Some(out_dir.with_file_name("run").join("stdout")),
                     Some(out_dir.with_file_name("output"))] {
            if let Some(value)=item {
                out.write_all(b"+").unwrap();
                out.write_all(value.as_os_str().as_bytes()).unwrap();
            }
            out.write_all(&[0]).unwrap();
        }
    }
}
'''
    (work/"location_reference.rs").write_text(program)
    subprocess.run(["rustc","--edition=2021","location_reference.rs","-o","location_reference"],
                   cwd=work,check=True)
    roots=[b"",b".",b"..",b"../",b"./file",b"//",b"/",b"//out",b"/./out/",
           b"/a//b/../",b"x",b"out/",b"/a/",b"foo/bar",b"a//./b/c/./",b"//a//",
           b"/bad\xff/out",b"\x80",b"/x/./.hidden",b"test/../build/out",b"./"]
    names=[b"file",b"",b"/abs",b"x//y",b"./",b"/",b"../a",b".",b"\xff"]
    pairs=[(r,names[i%len(names)]) for i,r in enumerate(roots)]
    pairs.extend([(b"dir",b""),(b"dir/",b"/"),(b"",b"/abs"),(b"/",b"file")])
    answers=subprocess.check_output([work/"location_reference"],
        input=b"\0".join(word for pair in pairs for word in pair)).split(b"\0")
    assert answers.pop()==b"" and len(answers)==4*len(pairs)
    return "".join(json.dumps([i%4,pairs[i//4][0].hex(),pairs[i//4][1].hex(),
                              answer[1:].hex() if answer else None])+"\n"
                   for i,answer in enumerate(answers))


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        mode,base,name,want=json.loads(line)
        data=bytes.fromhex(want or "")
        n=len(data)
        call=f"at_audit_location(mode: {mode}, base: {literal(bytes.fromhex(base))}, name: {literal(bytes.fromhex(name))}, edit dst: dst.as_mut_slice()"
        b=[f"pub fn test_at_audit_location_{i}() -> bool:","\tfacets fuel",
           f"\tvar dst: FixedArray[u8,{n+1}]=fixed_new()","\tdst[0]=11"]
        if n:
            b.append(f"\tif {call}.take_mut({n-1}))!={n} or dst[0]!=11: return false")
        b.extend([f"\tdst[{n}]=37",f"\tif {call}.take_mut({n}))!= {-1 if want is None else n} or dst[{n}]!=37: return false",
                  f"\treturn dst.as_slice().eq_at(0,{literal(data)})\n"])
        yield "\n".join(b)
    yield '''pub fn test_at_invalid_location() -> bool:
	facets fuel
	var dst: FixedArray[u8,1]=fixed_new()
	return at_audit_location(mode: 4, base: b"x", name: b"", edit dst: dst.as_mut_slice())== -2
'''
