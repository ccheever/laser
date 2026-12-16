"""Check the contract vendor set as a consumer in an otherwise empty directory."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from cargo_reports import cargo_libraries
from parser_vectors import replay
from publish_parser import publish
from test_report import complete, TIMEOUT


LASER=os.environ["LASER"]
MODULES=["motion_slots.lsrk","motion_slot_edits.lsrk","motion_style_core.lsrk","motion_style.lsrk"]
TESTS=["test_motion_style.lsrk","test_motion_slots.lsrk"]
ARMS=["native-o3","native-asan-ubsan","pilot"]


def run(*args,cwd=None,reject=False):
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if p.returncode!=int(reject):
        raise RuntimeError((args,p.returncode,p.stdout[:1600]))
    return p.stdout


def native(folder,entries,reject=False):
    result=json.loads(run(LASER,"test",*entries,*TIMEOUT,"--json",cwd=folder,reject=reject))
    complete(result,*entries)
    assert result["arms"]==ARMS and result["ok"]!=reject,result
    assert all(not e["fuel_exhausted"] for e in result["entries"]),result
    if reject:
        assert result["failed"]>0,result
    return {e["path"]:sorted(t["name"] for t in e["tests"]) for e in result["entries"]}


def prepare(folder):
    for name in MODULES+TESTS+["libm-LICENSE.txt"]:
        shutil.copyfile(Path("shared")/name,folder/name)
    counts,body=replay()
    (folder/"vectors.lsrk").write_text(body)
    private=(folder/"motion_style_core.lsrk").read_text()+"\n"+Path("oracle/parser_private.lsrk").read_text()
    (folder/"private.lsrk").write_text(private)
    return counts


def quick(folder):
    # kmutate copies the source under test. Exercise its behavior without
    # re-generating it or comparing its text against a clean implementation.
    prepare(folder)
    imports={}
    bodies=[]
    for name in TESTS+["vectors.lsrk"]:
        source=(folder/name).read_text()
        for module,fields in re.findall(r'^from "(\w+.lsrk)" import (.*)$',source,re.M):
            imports.setdefault(module,set()).update(fields.split(", "))
        bodies.append(re.sub(r'^from .*\n','',source,flags=re.M))
    header=''.join(f'from "{m}" import '+", ".join(sorted(names))+"\n" for m,names in imports.items())
    (folder/"quick.lsrk").write_text(header+"\n".join(bodies))
    tests=native(folder,["quick.lsrk","private.lsrk"])
    assert len(tests["quick.lsrk"])==9 and len(tests["private.lsrk"])==1
    return tests


def stock(folder):
    target=Path(os.environ["CARGO_TARGET_DIR"])/"motion/stock"
    log=run("cargo","build","--offline","--locked","--manifest-path",
            folder.parent/"stock/Cargo.toml","--target-dir",target,
            "-p","exact-motion","--message-format=json")
    libs=cargo_libraries(log.decode())
    deps=["-Ldependency="+str(p) for p in sorted({lib.parent for lib in libs.values()})]
    binary=folder/"capture"
    run("rustc","--edition=2021","--extern","stock="+str(libs["exact_motion"]),
        *deps,"oracle/contract_slots.rs","-o",binary)
    output=run(binary)
    assert output==gzip.decompress(Path("oracle/contract_slots.txt.gz").read_bytes())
    return len(output.splitlines())


def check(root):
    publish()
    root.mkdir(parents=True,exist_ok=True)
    count=stock(root)
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        folder=Path(tmp)
        counts=prepare(folder)
        assert count==counts["computed"]
        files=MODULES+TESTS+["libm-LICENSE.txt","vectors.lsrk","private.lsrk"]
        hashes={name:hashlib.sha256((folder/name).read_bytes()).hexdigest() for name in files}
        entries=TESTS+["vectors.lsrk","private.lsrk"]
        suites=native(folder,entries)
        assert [len(suites[key]) for key in entries]==[4,3,2,1]
        verified={}
        wasm={}
        for name in entries:
            result=json.loads(run(LASER,"verify",name,"--target=native64","--lean","--json",cwd=folder))
            assert result["ok"] and result["lean_certify_ok"]
            verified[name]=dict(approved=result["lean_approved_sites"],total=result["lean_total_sites"])
            dest=folder/(name+".wasm")
            meta=json.loads(run(LASER,"build",name,"--target=wasm32","--release",
                                "--lean","--json","-o",dest,cwd=folder))
            assert meta["ok"] and meta["verification_mode"]=="lean4"
            names=json.loads(run("node","oracle/parser_tests.mjs",dest))
            assert names==suites[name],(names,suites[name])
            wasm[name]=dict(approved=meta["lean_approved"],total=meta["lean_total"],
                            size=meta["wasm_bytes"],tests=names)
        return dict(sha256=hashes,arms=ARMS,counts=counts,native=suites,
                    verified=verified,wasm32=wasm,report_version=2)


if __name__=="__main__":
    if sys.argv[1:]==["--quick"]:
        with tempfile.TemporaryDirectory() as tmp:
            print(json.dumps(quick(Path(tmp))))
    else:
        print(json.dumps(check(Path(sys.argv[1]))))
