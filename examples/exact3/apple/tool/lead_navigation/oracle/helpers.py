"""Build the hostless reference in the private workspace. No app or network is started."""
import json
from collections import Counter
import shutil
from stock import *

tests=Path(os.environ["RUST_TREE"])/"apple/tool/tests"


def stage():
    folder=tree/"apple/tool/examples/nav_helpers"
    folder.mkdir(parents=True,exist_ok=True)
    for file in ["applier_helpers.rs","wake_pair.rs"]:
        shutil.copyfile(tests/"navigation"/file,folder/file)
    def section(name,lo,hi):
        return "".join((tests/name).read_text().splitlines(keepends=True)[lo-1:hi])
    tab=lambda a,b:section("tab_observation.rs",a,b)
    main=(here/"helpers.rs").read_text()
    main=main.replace("// ORIGINAL MEASURE",section("navigation_phase.rs",28,37))
    main=main.replace("// ORIGINAL LABEL",section("navigation/field_turn.rs",10,16))
    main=main.replace("// ORIGINAL TAB LOOP",tab(53,64)+tab(67,69)+tab(80,82))
    main=main.replace("// ORIGINAL REPLY",tab(85,93)+tab(98,98))
    (folder/"main.rs").write_text(main)


def harvest():
    env=setup()
    stage()
    cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","nav_helpers"]
    with (work/"nav-helpers.log").open("w") as log:
        text=subprocess.check_output(cmd,env=env,cwd=tree,stderr=log,text=True)
    (work/"nav-helpers.jsonl").write_text(text)
    counts=Counter(json.loads(line)[0] for line in text.splitlines())
    print(counts)
    assert counts==dict(swift=3,wake=64,tab=25,observed=1,root=7)


if __name__=="__main__":harvest()
