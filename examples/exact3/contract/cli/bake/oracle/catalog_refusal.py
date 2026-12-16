"""Refuse a stale catalog handle even for a zero-resource publication."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
env = os.environ
env["BAKE_CLI"] = str(root.parent)
tmp = Path(env["CARGO_TARGET_DIR"]) / "cli-bake"
tmp.mkdir(exist_ok=True, parents=True)
with tempfile.TemporaryDirectory(dir=tmp) as path:
    dest = Path(path) / "bake"
    env["TMPDIR"] = path
    shutil.copytree(root, dest)
    source = dest / "publication.lsrk"
    original = source.read_text()
    # Model a caller advancing its handle immediately after publication.
    # The published row is immutable. No producer or helper is patched.
    def stale(s):
        return s.replace("let session=cli_catalog_session", "var session=cli_catalog_session").replace(
            "\t\tif size<", "\t\tsession.catalog+=1\n\t\tif size<")
    (dest / "oracle/wasm.js").write_text("""
const fs=require('node:fs')
const w=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('bake.wasm'))).exports
const p=w.memory.grow(1)*65536
const d=new DataView(w.memory.buffer)
for(const [i,x] of [p+16,5,p+32,4].entries())d.setUint32(p+4*i,x,true)
require('node:assert/strict').equal(w.laser_cli_bake_catalog_entry(p,p+8,p+40),0)
console.log("catalog return",Number(d.getBigInt64(p+40,true)))
""")
    def run(s):
        source.write_text(stale(s))
        r = subprocess.run(["./oracle/audit.sh"], cwd=dest, capture_output=True, text=True)
        assert not r.returncode, r.stdout + r.stderr
        return int(r.stdout.split("catalog return ")[1])

    print("line","was","became","return",sep="\t")
    control=run(original)
    print(0,"control","control",control,sep="\t",flush=True)
    assert control==-2
    for row in csv.DictReader((root/"oracle/revision-seeds.tsv").read_text().splitlines(),
                              delimiter="\t",quoting=csv.QUOTE_NONE):
        if row["file"]!="publication.lsrk" or row["result"]!="SURVIVED" or int(row["line"])<41:
            continue
        lines=original.splitlines(True)
        i=int(row["line"])-1
        assert lines[i].strip()==row["source"] and lines[i].count(row["was"])==1
        lines[i]=lines[i].replace(row["was"],row["became"])
        got=run("".join(lines))
        print(i+1,row["was"],row["became"],got,sep="\t",flush=True)
        assert got==4
