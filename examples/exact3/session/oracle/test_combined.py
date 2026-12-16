"""A scratch-only consumer, a provider split across files and a nested vendor."""
import json
from replay_result import complete
import os
from pathlib import Path
import subprocess
import tempfile
from combined import assemble, namespaced


def shared_reader():
    code='const SC_ROM: Slice[u8]=b"sc_word SC_ROM"\n// sc_word\nfn sc_word() -> u32:\n\treturn SC_ROM.len\n'
    joined=namespaced("inspect",code)
    assert 'inspect_SC_ROM: Slice[u8]=b"sc_word SC_ROM"' in joined
    assert "// sc_word\nfn inspect_sc_word" in joined and "return inspect_SC_ROM.len" in joined
    for name,folder in (("hosting","joined"),("selection","closure")):
        path=Path(name,folder,"writer.lsrk")
        path.parent.mkdir(parents=True)
        path.write_text("fn host_shared() -> u32:\n\treturn 1\n")
        Path(name,"sources.order").write_text(folder+"/writer.lsrk\n")
    for run in ("same","different"):
        destination=Path(run)
        destination.mkdir()
        try:
            assemble(["selection","hosting"],destination,{})
        except ValueError as error:
            assert run=="different" and "writer.lsrk" in str(error)
        else:
            assert run=="same"
            assert (destination/"session.lsrk").read_text().count("fn host_shared(")==1
            Path("hosting/joined/writer.lsrk").write_text("// changed\n")
    print("Schema literals preserved, unequal host readers refused")


def exercise():
    for name in ("left","right"):
        dep=Path(name,"vendor/graph")
        dep.mkdir(parents=True)
        (dep/"low.lsrk").write_text("pub fn low(i: u32) -> u32:\n\treturn i+1\n")
        (dep.parent/"high.lsrk").write_text('''from "graph/low.lsrk" import low
pub fn high(i: u32) -> u32:
	return low(i:)
''')
    Path("left/src").mkdir()
    Path("left/sources.order").write_text("src/one.lsrk\nsrc/two.lsrk\n")
    Path("left/src/one.lsrk").write_text('''from "../vendor/high.lsrk" import high
pub fn first_entry(i: u32) -> u32:
	return high(i:)
''')
    Path("left/src/two.lsrk").write_text('''from "one.lsrk" import first_entry
from "../../types.lsrk" import SesSpan
pub fn second_entry(row: SesSpan) -> u32:
	return first_entry(i: row.count)
''')
    Path("right/use.lsrk").write_text('''from "left.lsrk" import second_entry
from "vendor/high.lsrk" import high
from "../types.lsrk" import SesSpan
pub fn test_read() -> bool:
	let pair=SesSpan(first: 1,count: 6)
	return second_entry(row: pair)==high(i: 6) and second_entry(row: pair)==7
''')
    Path("good").mkdir()
    assemble(["left","right"],Path("good"),{})
    data=complete(json.loads(subprocess.check_output([os.environ["LASER"],"test","session.lsrk","--json"],cwd="good")),"session.lsrk")
    assert data["passed"]==1 and data["ok"] and not data["fuel_exhausted"]
    print("nested provider",data["arms"])
    Path("conflict").mkdir()
    Path("right/vendor/graph/low.lsrk").write_text("pub fn low(i: u32) -> u32:\n\treturn i+2\n")
    try:
        assemble(["left","right"],Path("conflict"),{})
    except ValueError as e:
        assert "low.lsrk" in str(e)
        print(e)
    else:
        raise AssertionError("different duplicate provider accepted")


if __name__=="__main__":
    root=Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        os.chdir(stage)
        try:
            Path("types.lsrk").write_bytes((root/"types.lsrk").read_bytes())
            shared_reader()
            exercise()
        finally:
            os.chdir(root)
