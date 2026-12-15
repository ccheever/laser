"""One program linked separately to the stock and overlaid game crates."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

def build(game, env, name):
    cmd=["cargo","build","--offline","--locked","-p","exact-game-core","--message-format=json"]
    data=subprocess.check_output(cmd,cwd=game,env=env,text=True)
    files=[Path(f) for line in data.splitlines() for f in json.loads(line).get("filenames",[])]
    lib,=set(f for f in files if f.name=="libexact_game_core.rlib")
    libs=sorted({"-Ldependency="+str(f.parent) for f in files})
    cmd=["rustc","--edition=2021",str(Path.cwd()/"probe.rs"),"--extern","exact_game_core="+str(lib),*libs,"-o",str(Path.cwd()/name)]
    if name=="adapted":
        cmd.append("-Lnative="+str(Path.cwd()))
    subprocess.run(cmd,cwd=game,env=dict(env,CARGO_PKG_NAME="exact-game-core"),check=True)

def compare(game,reference_env):
    here=Path(__file__).resolve().parent
    original=Path(os.environ["RUST_TREE"])/"game"
    main=(original/"core/tests/hier/main.rs").read_text()
    Path("fixtures.rs").write_text(main[main.index("macro_rules!"):main.index("#[path")]+main[main.index("use exact_game_core::math"):])
    trace=(here.parent/"trace.rs").read_text()
    Path("probe.rs").write_text((here/"probe.rs").read_text()+trace[:trace.index("// Preserve")])
    Path("edges.rs").write_text((here/"edges.rs").read_text())
    build(original,reference_env,"stock")
    build(game,os.environ.copy(),"adapted")
    # The two programs are independent; run them side by side. The edge
    # sweep leaves out the inputs on which the reference allocates 16 GiB;
    # should another reach that, stop both rather than load a shared host.
    with open("stock.log","wb") as a, open("adapted.log","wb") as b:
        runs=[subprocess.Popen([name],stdout=out) for name,out in [("./stock",a),("./adapted",b)]]
        while any(r.poll() is None for r in runs):
            for r in runs:
                rss=subprocess.run(["ps","-o","rss=","-p",str(r.pid)],stdout=subprocess.PIPE,text=True).stdout.strip()
                if rss.isdigit() and int(rss)>4*2**20:
                    for q in runs: q.kill()
                    raise RuntimeError("probe passed 4 GiB resident; see stock.log and adapted.log")
            time.sleep(1)
        assert [r.returncode for r in runs]==[0,0]
    expected=Path("stock.log").read_bytes()
    actual=Path("adapted.log").read_bytes()
    assert expected==actual and expected
    return dict(lines=len(expected.splitlines()),sha256=hashlib.sha256(actual).hexdigest(),
                commands=["cargo build --offline --locked -p exact-game-core --message-format=json","rustc --edition=2021 probe.rs --extern exact_game_core=<cargo-artifact>","./stock","./adapted"])
