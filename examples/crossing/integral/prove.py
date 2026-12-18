"""Bind the independent value lemma to the complete private test leaf."""
from pathlib import Path
import json
import os
import subprocess
import sys
from build import HERE, run

ROOT = HERE.parents[2]
LAKE = ROOT/"lean/LaserCheck"


def prove(w):
    digest_module = ROOT/"crates/laser-sunfish/src/blake3.rs"
    query = json.loads(run(w,os.environ["LASER"],"query","region","area.lsrk","tree.lsrm","--json"))
    words = [int(op["word"],16) for op in query["code"]]
    assert len(words)==40 and [e["offset"] for e in query["code"]]==list(range(0,160,4))
    (w/"image.bin").write_bytes(b"".join(x.to_bytes(4,"little") for x in words))
    (w/"digest.rs").write_text(f'#[path={json.dumps(str(digest_module))}] mod laser_sunfish;\n'
        'fn main(){println!("{}",laser_sunfish::blake3_hex(include_bytes!("image.bin")));}')
    run(w,"rustc","--edition=2024","digest.rs","-o","digest")
    digest = run(w,w/"digest").strip()
    for caller in ["construct","extend"]:
        j = json.loads((w/f"tree-{caller}.json").read_text())
        for key in ("source_blake3","region_blake3"):
            assert query[key]==j[key]
        assert j["passed"] and j["direct_site_checked"] and j["caller"]==caller
        assert j["direct_leaf_blake3"]==digest and j["direct_linked_words"]==len(words)
    print("Both links match", digest)
    env = dict(os.environ, LEAN_PATH=str(w),
               ELAN_TOOLCHAIN=(LAKE/"lean-toolchain").read_text().strip())
    # lake's default executable build can leave the optional proof modules stale.
    (w/"RegionCredits.lean").write_bytes((LAKE/"LaserCheck/RegionCredits.lean").read_bytes())
    subprocess.run(["lean","-j2","-o","RegionCredits.olean","RegionCredits.lean"],
                   env=env,cwd=w,check=True)
    for reject in (False,True):
        image = words.copy()
        if reject:
            image[18] ^= 1<<29   # first output ADD becomes SUB, never run
        path = w/("Changed.lean" if reject else "Table.lean")
        src = (HERE/"Table.lean").read_text()
        assert src.count("-- IMAGE")==1
        path.write_text(src.replace("-- IMAGE","def image : List Nat := "+str(image)))
        result = subprocess.run(["lean","-j2","-M","2048","-DwarningAsError=true",path],cwd=w,
                                env=env,capture_output=True,text=True)
        log = result.stdout+result.stderr
        path.with_suffix(".log").write_text(log)
        if reject:
            assert result.returncode and "Type mismatch" in log and "timeout" not in log,log[:500]
            print("Changed ADD refused")
        else:
            assert result.returncode==0,log[:800]
            assert log.splitlines()==[f"'Table.{name}' depends on axioms: [propext, Classical.choice, Quot.sound]"
                                      for name in ("table","row")]
            print(log.strip())


if __name__=="__main__":
    assert __debug__
    prove(Path(sys.argv[1]).resolve()/"jade")
