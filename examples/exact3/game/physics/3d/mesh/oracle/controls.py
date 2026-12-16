"""Skip or corrupt each runtime call in a disposable generated binding."""
import sys
import os
import json
import shutil
import hashlib
import subprocess
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build, crate, rust, run, evidence
from integration import copy_workspace
from overlay import install

# Write outputs and in/out arguments are also part of the answer.
wrong={
    "mesh_words":"return Ok(0);", "mesh_scratch":"return Ok(0);",
    "query_frame":"return Ok(Default::default());","sweep_pair":"return Ok(0);",
    "owned_source_contact":"return Ok(Default::default());","source_route":"return Ok(3);",
    "scratch_create":"return Ok(P3ContactScratch{limit:0,..Default::default()});",
    "mesh_seal":"return Ok(1);", "mesh_publish":"return Ok(Default::default());",
    "mesh_shape_bytes":"return Ok(0);", "mesh_encode":"return Ok(0);",
    "mesh_decode":"return Ok(GDReader{code:1,..Default::default()});",
    "mesh_topology":"return Ok(Default::default());",
    "mesh_clusters":"dst.fill(0);return Ok(0);",
    "mesh_admission":"return Ok(false);",
    "query_node":"return Ok(s[3]);","query_corner":"return Ok(Default::default());",
    "mesh_placed_frame":"return Ok(Default::default());",
    "part_contact":"return Ok(Default::default());","mesh_snapshot":"return Ok(Default::default());",
    "sweep_scan":"return Ok(P3GeoScan{i:u32::MAX,..Default::default()});",
    "region_begin":"return Ok(Default::default());",
    "region_offer":"*best=P3RegionRank{index:u32::MAX,..Default::default()};return Ok(false);",
    "mesh_pick":"return Ok(Default::default());",
    "mesh_bound":"return Ok(P3RegionBound{state:1,..Default::default()});",
    "region_visit":"*bound=P3RegionBound{state:1,..Default::default()};return Ok(false);",
}


def faults():
    source=(build/"joined-abi/joined.rs").read_text()
    for name,action in wrong.items():
        start=source.index("{",source.index("pub fn p3_"+name+"("))+1
        end=source.index("    Ok(out_ret)",start)
        def inject(mode):
            return f'\n    if std::env::var("P3_FAULT").as_deref()==Ok("{mode}-{name}"){{{action}}}\n'
        source=source[:start]+inject("skip")+source[start:end]+inject("replace")+source[end:]
    (build/"faults.rs").write_text(source)
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=group_bridge","faults.rs",
        "-L.","-lstatic=joined","-o","libfaults.rlib")


def compile_observers():
    faults()
    args=rust(True)
    deps=run("cargo","build","--locked","--offline","--release","-p","exact-game-replay","--message-format=json",cwd=crate.parents[1])
    for line in deps.splitlines():
        item=json.loads(line)
        if item["reason"]!="compiler-artifact":continue
        for f in item["filenames"]:
            if f.endswith((".rlib",".so",".dylib")):
                args+=["-L","dependency="+str(Path(f).parent)]
                if item["target"]["name"]=="exact_game_replay":
                    args+=["--extern","exact_game_replay="+f]
    args.remove("-O")
    args+=["--test","-Cdebug-assertions=no","--crate-name=exact_game_physics_3d","src/lib.rs"]
    for projected in (False,True):
        name="control" if projected else "reference-observer"
        work=build/(name+"-src")
        if work.exists():shutil.rmtree(work)
        copy_workspace(crate.parents[1],work)
        target=work/"game/physics/3d"
        if projected:
            install(target/"src")
            args+=["-Ldependency="+str(build),"--extern","group_bridge="+str(build/"libfaults.rlib")]
        with (target/"src/geometry/mesh.rs").open("a") as stream:
            stream.write("\n"+Path("mesh/oracle/observer.rs").read_text())
        os.environ.update(CARGO_MANIFEST_DIR=str(target),CARGO_PKG_NAME="exact-game-physics-3d")
        run(*args,"-o",build/name,cwd=target)


def check():
    tests=["mesh_runtime_observer","a_ricochet_meets_another_cluster_of_the_same_mesh"]
    def observe(binary,tag,test):
        cmd=["./"+binary,test,"--include-ignored","--nocapture","--test-threads=1"]
        p=subprocess.run(cmd,cwd=build,env=dict(os.environ,P3_FAULT=tag),capture_output=True,text=True,timeout=60)
        log=p.stdout+p.stderr
        (build/(binary+"-"+tag+"-"+test+".log")).write_text(log)
        assert p.returncode in (0,101) and "running 1 test" in log and "0 ignored" in log,log[-600:]
        return p.returncode,[line.split("M ",1)[1] for line in log.splitlines() if "M " in line]
    answers=[]
    for test in tests:
        base=observe("reference-observer","stock",test)
        actual=observe("control","unmodified",test)
        assert base[0]==0 and base==actual,(test,base[0],actual[0])
        answers.append(base)
    assert any(line.startswith("winner") for line in answers[0][1])
    refused={}
    for name in wrong:
        index=int(name in ("mesh_bound","region_visit"))
        for mode in ("skip","replace"):
            tag=mode+"-"+name
            actual=observe("control",tag,tests[index])
            if actual!=answers[index]:
                refused[tag]="assertion" if actual[0] else "different output"
            else: print("SURVIVED",tag,flush=True)
    assert len(refused)==len(wrong)*2
    evidence["controls"]=dict(tests=tests,refused=refused,observer_sha256=hashlib.sha256(json.dumps(answers).encode()).hexdigest())
    print("Runtime controls",len(refused),flush=True)


if __name__=="__main__":
    if "reuse" not in sys.argv:compile_observers()
    check()
    (build/"controls.json").write_text(json.dumps(evidence,indent=2)+"\n")
