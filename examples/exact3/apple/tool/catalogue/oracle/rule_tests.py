"""Reproduce first-rule splitting from the exact pinned Rust function."""
import json
import subprocess
import os
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"rule_vectors.jsonl"


def harvest(work):
    rust=Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue_audit.rs"
    text=rust.read_text()
    start=text.index("fn dependencies(")
    body=text[start:text.index("\n}",start)+2]
    prefix="""use std::path::PathBuf;
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
"""
    suffix=r'''
fn main() {
    let data=std::env::args().nth(1).unwrap();
    match dependencies(&data) {
        Ok(paths) => {
            for path in paths {
                print!("{}\0", path.to_str().unwrap());
            }
        }
        Err(e) => print!("!{e}"),
    };
}
'''
    (work/"rule_reference.rs").write_text(prefix+body+suffix)
    subprocess.run(["rustc","--edition=2021","rule_reference.rs","-o","rule_reference"],cwd=work,check=True)
    lines=[]
    for case in ["",":",": ","a:","foo:x","\nfoo: path", "a\r\nb: x", "\r\n", "x: ",
                 "a:  \r\n","a: a  b", "a: a  b  ","a:  c\\ d  ab\\  cd   \nmore: x",
                 "a: \\\\ a\\q b\\", "a: ab\r", "a: abc\r\nunused", "a: /🧪/a\\ b.rs",
                 ": x: y",":  x", "x: \\\\  ", "x: \t\t ", "x: \\ ", "x: \\", "x: z\\\n next",
                 "x: a: b", "a:: c", "x: /a/b\tq x\\:\r\n", "x: \r\n", "x: /"]:
        raw=subprocess.check_output([work/"rule_reference",case]).decode()
        error=raw.startswith("!")
        paths=[] if error else raw.split("\0")[:-1]
        lines.append(json.dumps([case,paths,raw[1:] if error else ""]))
    return "\n".join(lines)+"\n"


def cases():
    for i,row in enumerate(vectors.read_text().splitlines()):
        raw,paths,error=json.loads(row)
        data=raw.encode()
        want=b"".join(x.encode() for x in paths)
        n=len(paths)
        bits=[f"pub fn test_at_rule_{i}() -> bool:", "\tfacets fuel",
              f"\tlet data={literal(data)}", "\tvar dst: FixedArray[u8,128]=fixed_new()",
              "\tvar cuts: FixedArray[u32,32]=fixed_new()"]
        fn="at_audit_rule(data:, edit dst: dst.as_mut_slice(), edit cuts: cuts.as_mut_slice().take_mut("
        bits.append(f"\tif {fn}{n})) != {-1 if error else n}: return false")
        if error:
            length=len(error.encode())
            bits.append(f"\tif at_audit_rule_error(edit dst: dst.as_mut_slice().take_mut({length-1})) != -{length}: return false")
            bits.append(f"\tif at_audit_rule_error(edit dst: dst.as_mut_slice().take_mut({length}))!={length}: return false")
            bits.append(f"\treturn dst.as_slice().eq_at(0,{literal(error.encode())})\n")
        else:
            pos=0
            for j,path in enumerate(paths):
                pos+=len(path.encode())
                bits.append(f"\tif cuts[{j}]!={pos}: return false")
            if raw == "x: /":
                bits.append("\tif at_audit_rule(data:, edit dst: dst.as_mut_slice().take_mut(1), edit cuts: cuts.as_mut_slice())!=1 or dst[0]!=47: return false")
            if n:
                bits.append(f"\tif not dst.as_slice().eq_at(0,{literal(want)}): return false")
                bits.append(f"\tif {fn}{n-1})) != -2: return false")
                bits.append("\treturn at_audit_rule(data:, edit dst: dst.as_mut_slice().take_mut(0), edit cuts: cuts.as_mut_slice()) == -2\n")
            else:
                bits.append("\treturn true\n")
        yield "\n".join(bits)
