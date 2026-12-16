"""Skip or corrupt each runtime call in a disposable generated binding."""
import re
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
    "mesh_shape_bytes":"return Ok(0);", "mesh_write":"return Ok(Default::default());",
    "mesh_read":"return Ok(1);",
    "mesh_directory":"return Ok(false);","mesh_vectors":"return Ok(false);",
    "mesh_topology":"return Ok(Default::default());",
    "mesh_clusters":"dst.fill(0);return Ok(0);",
    "mesh_resident":"return Ok(false);", "geo_covers":"return Ok(false);",
    "mesh_next_leaf":"return Ok(Default::default());",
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


def audit_entries(src):
    # Derive the surface from the compiled module and the portions of the
    # geometry and search adapters responsible for those mesh visitors.
    mesh=(src/"geometry/mesh.rs").read_text()
    geometry=(src/"geometry/mod.rs").read_text()
    search=(src/"ccd/search.rs").read_text()
    fragments=[mesh,geometry[geometry.index("fn mesh_snapshot("):],
               geometry[geometry.index("pub(crate) fn source_contact("):geometry.index("#[cfg(physics_sweep_progress)]",geometry.index("pub(crate) fn sweep_regions("))]]
    entries=set(re.findall(r"(?:k|kg)::p3_(\w+)\(", "\n".join(fragments)))
    entries.update(re.findall(r"group_bridge::p3_(mesh_bound|region_visit)\(",search))
    entries.update(re.findall(r"kg::p3_(mesh_placed_frame|mesh_directory|geo_covers|part_contact)\(",geometry))
    assert entries==wrong.keys(),(entries-wrong.keys(),wrong.keys()-entries)
    return sorted(entries)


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
            audit_entries(target/"src")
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
    entries=audit_entries(build/"control-src/game/physics/3d/src")
    for name in entries:
        index=int(name in ("mesh_bound","region_visit"))
        for mode in ("skip","replace"):
            tag=mode+"-"+name
            actual=observe("control",tag,tests[index])
            if actual!=answers[index]:
                refused[tag]="assertion" if actual[0] else "different output"
            else: print("SURVIVED",tag,flush=True)
        # A stock implementation must fail the dependency requirement.
        # Run the identical input through the original binary with the
        # replacement enabled. A Rust response ignores the poisoned K result.
        tag="replace-"+name
        stock=observe("reference-observer",tag,tests[index])
        if stock==answers[index] and tag in refused:
            refused["stock-"+name]="no response to poisoned K output"
    assert len(refused)==len(entries)*3
    evidence["controls"]=dict(entries=entries,tests=tests,refused=refused,observer_sha256=hashlib.sha256(json.dumps(answers).encode()).hexdigest())
    print("Runtime controls",len(refused),flush=True)


if __name__=="__main__":
    if "reuse" not in sys.argv:compile_observers()
    check()
    (build/"controls.json").write_text(json.dumps(evidence,indent=2)+"\n")
