"""Exercise the provenance of a lead rerun without invoking any group checks."""
import json
import os
from pathlib import Path
import tempfile
import subprocess
from unittest.mock import patch
from index import check, execute, observe, prepare, validated_suite


def build_mode():
    # Simulate each compiler failure independently of the real cold build.
    Path("types.lsrk").write_text("// frozen")
    group=Path("example")
    group.mkdir()
    (group/"demo.lsrk").write_text("pub fn value() -> u32:\n\treturn 4\n")
    evidence=Path("joined.json")
    evidence.write_text("unchanged")
    for failure in ("native","wasm","empty","none"):
        calls=[]
        def compiler(cmd,cwd,**options):
            assert cmd[:3]==(os.environ["LASER"],"build","session.lsrk")
            assert "--lean" in cmd and "--release" in cmd
            assert "fn value(" in (cwd/"session.lsrk").read_text()
            wasm="--target=wasm32" in cmd
            calls.append("wasm" if wasm else "native")
            if calls[-1]==failure:
                return subprocess.CompletedProcess(cmd,1,"","forced failure")
            artifact=cwd/("session.wasm" if wasm else "libsession.a")
            artifact.write_bytes(b"" if failure=="empty" else b"artifact")
            return subprocess.CompletedProcess(cmd,0,"","")
        with patch("combined.subprocess.run",side_effect=compiler):
            assert check({"example":{}},"build",Path("."))==(failure=="none")
        assert calls==(["native"] if failure=="native" else ["native","wasm"])
        assert evidence.read_text()=="unchanged"
    assert not check({},"build",Path("."))
    print("Both Lean builds required, no tests, Rust calls or evidence changes")


def isolated_output():
    with tempfile.TemporaryDirectory() as location:
        target=Path(location)
        live=target/"transport_k/evidence.json"
        live.parent.mkdir()
        live.write_text("old")
        group=target/"transport"
        group.mkdir()
        path=group/"evidence.json"
        path.write_text("published")
        def update(*args,**kwargs):
            live.write_text("fresh")
            stamp=live.stat().st_mtime_ns+10000000
            os.utime(live,ns=(stamp,stamp))
            return 1
        with patch("index.group_env",return_value={"CARGO_TARGET_DIR":str(target)}):
            with patch("index.subprocess.call",return_value=0):
                try:
                    execute("transport",group,target,{"groups":[]})
                except RuntimeError as err:
                    assert "no new group evidence" in str(err)
                else:
                    raise AssertionError("accepted stale transport evidence")
            assert path.read_text()=="published"
            with patch("index.subprocess.call",side_effect=update):
                assert execute("transport",group,target,{"groups":[]})==1
            assert path.read_text()=="fresh"
    print("Scratch transport reader requires a fresh report and retains failed status")


def exercise():
    row={"paths":"session/src/demo.rs"}
    source=Path("reference",row["paths"])
    source.parent.mkdir(parents=True)
    source.write_text("fn demo() {}\n")
    os.environ["RUST_TREE"]=str(Path("reference").resolve())
    original=Path("demo")
    rerun=Path("build/demo")
    for group in (original,rerun):
        group.mkdir(parents=True)
        (group/"coverage.csv").write_text(
            "rust_path,rust_lines,kind,status,rung,k_paths,notes\n"
            "session/src/demo.rs,1,src,partial,1,demo.lsrk,test\n")
        (group/"evidence.json").write_text('{"passed":1}\n')
    assert observe("demo",row,original)==observe("demo",row,rerun)
    (rerun/"evidence.json").write_text('{"passed":2}\n')
    result=observe("demo",row,rerun)
    assert result["sha256"]!=result["reproduced_sha256"]
    assert json.loads((original/"evidence.json").read_text())["passed"]==1
    saved=Path(result["reproduced_path"])
    assert saved.read_bytes()==(rerun/"evidence.json").read_bytes()
    assert observe("demo",row,original,result)==result
    saved.write_text("{}")
    try:
        observe("demo",row,original,result)
    except ValueError as error:
        assert "differs from the last run" in str(error)
    else:
        raise AssertionError("altered reproduction accepted")
    (original/"evidence.json").write_text('{"passed":3}\n')
    assert "reproduced_sha256" not in observe("demo",row,original,result)
    print("Independent report, collection, tampering and publication change passed")


def archive_helper():
    directory=Path("examples/exact3/session")
    directory.mkdir(parents=True)
    before=Path.cwd()
    os.chdir(directory)
    try:
        Path("types.lsrk").write_text("// example\n")
        Path("archive").mkdir()
        helper=Path("checks/oracle/adapter/browser.py")
        helper.parent.mkdir(parents=True)
        helper.write_text("def browser(work): return 'workspace'\n")
        Path("checks/evidence.json").write_text("{}")
        archive=prepare("archive",before/"lib")
        staged=archive.parent/helper
        assert staged.read_bytes()==helper.read_bytes()
        assert not (archive.parent/"checks/evidence.json").exists()
        staged.write_text("")
        assert helper.read_text()
        print("Archive sees an isolated copy of the browser helper")
        for group in ("sources","jobs"):
            Path(group).mkdir()
            Path(group,"evidence.json").write_text("{}")
        provider=Path("vendor/contract/syntax/members/test_steps.lsrk")
        for path,text in ((provider,"latest"),(Path("..")/provider.relative_to("vendor"),"latest"),
                          (Path("checks")/provider,"original")):
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_text(text)
        for group in ("checks","sources","jobs"):
            copy=prepare(group,before/"lib")
            assert copy.resolve()!=Path(group).resolve()
            if group=="checks":
                assert (copy/provider).read_text()=="latest"
                assert (Path(group)/provider).read_text()=="original"
            (copy/"evidence.json").write_text("changed")
            assert Path(group,"evidence.json").read_text()=="{}"
            assert (copy.parent/helper).read_text()==helper.read_text()
        print("Reopened group evidence stays with the new writer")
        header="group\tpaths\tneeds\tready\tstate\n"
        table=Path("GROUPS.tsv")
        def state(value):
            table.write_text(header+f"editing\tsession/src/edit.rs\t-\tyes\t{value}\n")
        Path("editing").mkdir()
        Path("editing/evidence.json").write_text("baseline")
        Path("shared").mkdir()
        Path("shared/source_files.lsrk").write_text("provider")
        state("lead")
        assert prepare("editing",before/"lib")==Path("editing")
        state("done")
        group=prepare("editing",before/"lib")
        assert group.resolve()!=Path("editing").resolve()
        report=group/"evidence.json"
        assert report.read_text()=="baseline"
        report.write_text("rerun")
        assert Path("editing/evidence.json").read_text()=="baseline"
        copied=group.parent/"shared/source_files.lsrk"
        assert copied.read_text()=="provider"
        copied.write_text("replacement")
        assert Path("shared/source_files.lsrk").read_text()=="provider"
        print("Completed editing reports and provider copies are isolated")
    finally:
        os.chdir(before)


def waits_inputs():
    from wait_replay import inputs
    root=Path("test_waits")
    group=root/"waits"
    frozen=root/"types.lsrk"
    files=[frozen,group/"a.lsrk",group/"vendor/b.lsrk",group/"oracle/cases.jsonl",
           group/"oracle/mutations.tsv",group/"oracle/check.py",group/"mutation-survivors.tsv"]
    for f in files:
        f.parent.mkdir(parents=True,exist_ok=True)
        f.write_text("original")
    prior=inputs(group)
    for f in files:
        f.write_text("changed")
        assert inputs(group)!=prior,f
        f.write_text("original")
    (group/"REPORT.md").write_text("new report")
    (group/"evidence.json").write_text("{}")
    assert inputs(group)==prior
    print("Changing waits source, vendor, records, replay or sample invalidates the digest")


def replay_entries():
    from replay_result import complete
    success=dict(path="a.lsrk",status="complete",tests=[dict(name="test_one",status="passed")])
    data=dict(test_report_version=2,entry_errors=0,passed=1,failed=0,ok=True,entries=[success])
    assert complete(data,"a.lsrk")["passed"]==1
    for changes in (dict(entries=[]),dict(entries=[success,success]),dict(entry_errors=1),
                    dict(entries=[dict(success,path="other.lsrk")]),
                    dict(entries=[dict(success,status="invalidated")]),
                    dict(entries=[dict(success,tests=[dict(status="not_run")])])):
        try:
            complete({**data,**changes},"a.lsrk")
        except ValueError:
            continue
        raise AssertionError(changes)
    print("Missing, additional, rejected and invalidated test entries refused")


def matched_replay():
    build=dict(ok=True,compiler_pin="pin",sha256="src",modules={"a":[]},inputs={"base":"digest"},groups=["a"])
    suite=dict(build,group_wasm=2,group_passed=2,shared="digest",replay_sha256="hash",cases={"shared":1,"a":2},wasm=3,passed=3,arms=["native-o3","native-asan-ubsan","pilot"])
    assert validated_suite(build,suite)["passed"]==3
    for changes in (dict(compiler_pin="old"),dict(sha256="stale"),dict(modules={}),dict(inputs={}),
                    dict(cases={"shared":1,"b":2}),dict(cases={"shared":1,"a":4}),dict(wasm=0),dict(group_passed=1),dict(group_wasm=3),dict(arms=["pilot"])):
        try:
            validated_suite(build,{**suite,**changes})
        except ValueError:
            continue
        raise AssertionError(changes)
    print("Mismatched library, group and backend reports refused")


if __name__=="__main__":
    root=Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        os.chdir(stage)
        try:
            build_mode()
            isolated_output()
            exercise()
            archive_helper()
            matched_replay()
            waits_inputs()
            replay_entries()
        finally:
            os.chdir(root)
