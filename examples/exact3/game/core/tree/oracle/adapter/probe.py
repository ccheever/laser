"""One program linked separately to the stock and overlaid game crates."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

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
    build(original,reference_env,"stock")
    build(game,os.environ.copy(),"adapted")
    expected=subprocess.check_output(["./stock"])
    actual=subprocess.check_output(["./adapted"])
    Path("stock.log").write_bytes(expected)
    Path("adapted.log").write_bytes(actual)
    assert expected==actual and expected
    return dict(lines=len(expected.splitlines()),sha256=hashlib.sha256(actual).hexdigest(),
                commands=["cargo build --offline --locked -p exact-game-core --message-format=json","rustc --edition=2021 probe.rs --extern exact_game_core=<cargo-artifact>","./stock","./adapted"])
