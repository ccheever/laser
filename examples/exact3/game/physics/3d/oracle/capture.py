"""Record an ordered sample of turns while the original eight scenarios run."""
from collections import defaultdict
from pathlib import Path
import re
import shutil


def capture(crate,build,cmd,run,evidence):
    root=build/"capture"
    if root.exists():
        shutil.rmtree(root)
    src=root/"3d/src"
    shutil.copytree(crate/"src",src)
    for provider in ("core","sources","hulls"):
        (root/provider).symlink_to(crate.parent/provider,target_is_directory=True)
    # Keep the actual math and tumble implementations untouched. Redirect
    # the callers of Turn::new to a recorder, which forwards to that method.
    for name in ("body.rs","ccd.rs"):
        p=src/name
        text=p.read_text()
        assert "tumble::Turn::new(" in text
        p.write_text(text.replace("tumble::Turn::new(","tumble::Turn::recorded("))
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+"\nmod capture;\n")
    shutil.copyfile("oracle/capture.rs",src/"capture.rs")
    turn=Path("oracle/turn.rs").read_text()
    (src/"sample.rs").write_text(turn[turn.index("fn emit("):turn.index("fn start(")])
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*cmd,"--crate-type=rlib","--crate-name=exact_game_physics_3d",
        lib,"-o","libcaptured.rlib")
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*cmd,"--extern","exact_game_physics_3d=libcaptured.rlib","--test",
        crate/"tests/tumble.rs","-o","scenarios")
    output=run("./scenarios","--test-threads=1","--nocapture")
    cases=defaultdict(list)
    records=[]
    for case,index,row in re.findall(r"CAP (\w+) (\d+) P3 (turn(?: [0-9a-f]{8})+)",output):
        cases[case].append(int(index))
        records.append(row)
    count=int(re.search(r"test result: ok. (\d+) passed",output)[1])
    assert count==len(cases)==8, (count,cases)
    evidence["scenario_samples"]=dict(cases)
    return records
