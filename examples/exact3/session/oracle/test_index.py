"""Exercise the provenance of a lead rerun without invoking any group checks."""
import json
import os
from pathlib import Path
import tempfile
from index import observe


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


if __name__=="__main__":
    root=Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        os.chdir(stage)
        try:
            exercise()
        finally:
            os.chdir(root)
