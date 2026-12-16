"""Measure both the fresh refusal and the hashed replay on a tiny import graph."""
import json
import os
from pathlib import Path
import sys
import tempfile
sys.path.append(str(Path("../oracle").resolve()))
from seeded import check, inputs
from subset import subset

source="""// Session edit implementation
fn edit_value(x: u32) -> u32:
	return x+1

fn edit_other() -> bool:
	return true
"""
tests="""pub fn test_edit_value() -> bool:
	return edit_value(x: 0)==1

pub fn test_edit_other() -> bool:
	return edit_other()
"""
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
    before=Path.cwd()
    dest=Path(d)/"editing"
    dest.mkdir()
    try:
        os.chdir(dest)
        for directory in ("oracle","vendor","../shared","../oracle"):
            Path(directory).mkdir()
        for name in ("sources.order","../types.lsrk","../oracle/replay_result.py",
                     "../shared/import.lsrk","vendor/ref.lsrk","oracle/reader.py",
                     "oracle/replay.lsrk","oracle/restore.lsrk","oracle/vectors.jsonl"):
            Path(name).write_text("")
        Path("oracle/seeds.tsv").write_text("return x+1\treturn x+2\n")
        assert "edit_other" not in subset(source,tests.split("pub fn test_edit_other")[0])
        Path("oracle/witness.tsv").write_text("return x+1\treturn x+2\ttest_edit_value\n")
        first={"commands":[]}
        check(dest,source,tests,first)
        data=json.loads(Path("oracle/seeded.json").read_text())
        assert data["refused"][0]["failed"]==["test_edit_value"] and data["refused"][0]["fast"]
        assert data["refused"][0]["control"]==["test_edit_value"]
        cached={"commands":[]}
        check(dest,source,tests,cached)
        assert not cached["commands"] and cached["seeded_sha256"]==first["seeded_sha256"]
        for path in data["inputs"]["files"]:
            p=Path(path)
            prior=p.read_bytes()
            p.write_bytes(prior+b"\n")
            assert inputs(source,tests)!=data["inputs"]
            p.write_bytes(prior)
        assert inputs(source,tests)==data["inputs"]
    finally:
        os.chdir(before)
