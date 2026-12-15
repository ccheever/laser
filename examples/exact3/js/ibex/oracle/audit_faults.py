"""Replay the twelve published audit edits independently in Wasm."""
import os
from pathlib import Path
import tempfile
from mutate import build_wasm, joined, source
import subprocess
import re

edits = {
    "strings": [
        ("0xff80ff80ff80ff80", "0xff00ff00ff00ff00"),
        ("192|(c>>6)", "192|(c>>7)"),
        ("(a-0xd800)*1024+(b-0xdc00)", "(b-0xdc00)*1024+(a-0xd800)"),
        ("for j in 0..<4:", "for j in 0..<3:"),
        (" or as_u64(start)>limit", ""),
        ("return bound+5", "return bound+6"),
    ],
    "capsec_carriers": [
        ("0xc05863","0xc05862"),
        ("b<4096","b<=4096"),
        ("hop>=10","hop>=11"),
        ('if ibx_equal_ci(name:, literal: b"proxy-authorization"): return true',''),
        ("a==169 and b==254","a==169 and b==253"),
        ("post and status<=302","post and status<302"),
    ],
}

# Start with a nonzero header as in the Rust differential. Short texts
# alone cannot expose a missing high byte in a zero-filled output.
overwrite = """
@export_abi
pub fn test_ibx_length_overwrite() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,6]=fixed_new()
	dst[4]=91
	let end=ibx_string(raw: b"a",wide: false,edit dst: dst.as_mut_slice(),start: 0,limit: 6)
	return end==6 and dst[4]==0 and dst[5]==97
"""


def replay(src, name, body):
    program, count = joined(name,body)
    if name == "strings":
        program += overwrite
        count += 1
    src.write_text(program)
    wasm = build_wasm(src)
    result = subprocess.run(["node","oracle/wasm.js",wasm],text=True,capture_output=True)
    if result.returncode == 0:
        assert int(result.stdout.split()[-1])==count
        return None
    failure = re.search(r"Error: (laser_test_ibx_\w+)",result.stderr)
    if not failure:
        raise RuntimeError(result.stderr)
    return failure[1]


if __name__=="__main__":
    out=Path(os.environ["CARGO_TARGET_DIR"])
    out.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        number=0
        for name,changes in edits.items():
            body=source(name)
            src=Path(tmp)/"audit.lsrk"
            assert replay(src,name,body) is None
            for before,after in changes:
                number+=1
                assert body.count(before)==1,before
                failed=replay(src,name,body.replace(before,after))
                assert failed,f"M{number} survived"
                print(f"M{number}",name,failed,sep="\t",flush=True)
