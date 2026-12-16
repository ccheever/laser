"""A scratch-only consumer, a provider split across files and a nested vendor."""
import json
from replay_result import complete
import os
from pathlib import Path
import subprocess
import tempfile
from combined import assemble, namespaced, share_reader


def native_names():
    from suite import qualify_replay
    provider=Path("repeated.lsrk")
    provider.write_text("fn match_id() -> u32:\n\treturn 11\n")
    middle=Path("middle.lsrk")
    middle.write_text('from "repeated.lsrk" import other\n')
    src=('from "middle.lsrk" import value\nfn match_id() -> u32:\n\treturn 7\n'
         '// match_id()\npub fn test_read() -> bool:\n'
         '\treturn match_id()==7 and b"match_id".len==8\n')
    transformed=qualify_replay(Path("."),src)
    assert transformed.count("ses_replay_match_id")==2
    assert transformed.replace("ses_replay_match_id","match_id")==src
    assert 'b"match_id"' in transformed and '// match_id()' in transformed
    assert qualify_replay(Path("."),transformed)==transformed
    Path("helper.lsrk").write_text('@export_abi\npub fn increment(n: u32) -> u32:\n\treturn n+1\n')
    Path("reader.lsrk").write_text('from "helper.lsrk" import increment\npub fn read(n: u32) -> u32:\n\treturn increment(n:)\n')
    program=('from "reader.lsrk" import read\nfn increment(n: u32) -> u32:\n\treturn n+1\n'
             'pub fn test_increment() -> bool:\n\treturn read(n: 4)==increment(n: 4)\n')
    Path("qualified.lsrk").write_text(qualify_replay(Path("."),program))
    result=subprocess.check_output([os.environ["LASER"],"test","qualified.lsrk","--json"],text=True)
    stats=complete(json.loads(result),"qualified.lsrk")
    assert stats["passed"]==1 and stats["ok"] and not stats["fuel_exhausted"]
    print("Nested private function isolated, byte strings and comments preserved")


def embedded_readers():
    provider=Path("reader.lsrk")
    source="pub record Item:\n\tid: u32\n\npub fn key(row: Item) -> u32:\n\treturn row.id\n"
    provider.write_text(source)
    names=["Item","key"]
    share_reader(provider,names,source.replace("pub fn","fn"))
    for changed in ("",source+source,source.replace("u32","u64"),
                    source.replace("return row.id","return row.id+1")):
        try:
            share_reader(provider,names,changed)
        except ValueError as error:
            assert "reader.lsrk" in str(error)
        else:
            raise AssertionError("an incompatible embedded reader was accepted")
    print("Missing, repeated and mismatched embedded readers refused")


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


def driver_arena(root):
    from suite import replay_source
    dest=Path("driver_arena")
    dest.mkdir()
    (dest/"types.lsrk").write_bytes((root/"types.lsrk").read_bytes())
    (dest/"hits.lsrk").write_bytes((root/"shared/hits.lsrk").read_bytes())
    body='''from "types.lsrk" import SesHit
from "hits.lsrk" import ses_hit_append, ses_hit_next

pub fn test_ses_driver_replay_loan() -> bool:
	var hits: Arena[SesHit]=arena_new(0)
	var cursor: FixedArray[u32,1]=fixed_new()
	var hit=SesHit(work: 0,reply: 0)
	if not ses_hit_append(edit hits:,event: 1,work: 3,reply: 5): return false
	if not ses_hit_next(edit hits:,edit observed: cursor.as_mut_slice(),edit hit:): return false
	return hit.work==3 and hit.reply==5 and cursor[0]==1
'''
    (dest/"session.lsrk").write_text(body)
    replay=replay_source(dest)
    assert (dest/"session.lsrk").read_text()==body
    assert 'from "hits.lsrk"' not in replay and replay.count('fn ses_hit_append(')==1
    (dest/"consumer.lsrk").write_text(replay)
    subprocess.run([os.environ["LASER"],"build","consumer.lsrk","--lean","--release","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o","consumer.wasm"],cwd=dest,check=True)
    assert int(subprocess.check_output(["node",root/"checks/oracle/wasm.js","consumer.wasm"],cwd=dest))==1
    print("Driver hit arena passed on the archive replay stack")


if __name__=="__main__":
    root=Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        os.chdir(stage)
        try:
            Path("types.lsrk").write_bytes((root/"types.lsrk").read_bytes())
            driver_arena(root)
            native_names()
            embedded_readers()
            shared_reader()
            exercise()
        finally:
            os.chdir(root)
