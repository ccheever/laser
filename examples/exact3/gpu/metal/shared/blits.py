"""Pinned Metal method and recording encoder for the shared texture copy."""
from pathlib import Path
import os
import shutil


def method(source):
    start = source.index("pub(crate) struct TextureCopy<'a>")
    return source[start:source.index("pub(crate) fn bind(",start)]


def harvest(work,run,record=False):
    original=Path(os.environ["RUST_TREE"],"gpu/metal/src/ffi/encode.rs").read_text()
    (work/"copy_reference.rs").write_text(method(original))
    shutil.copyfile("shared/copy.rs",work/"copy.rs")
    run(["rustc","--edition=2024","-O",work/"copy.rs","-o",work/"copy_trace"],"copy-build.log")
    result=run([work/"copy_trace"],"copy-reference.log")
    saved=Path("shared/copy.tsv")
    if record: saved.write_text(result)
    assert result==saved.read_text(), "Metal texture copy observations changed"


def proof():
    import csv
    import hashlib
    sweep=Path("shared/copy-sweep.tsv")
    rows=list(csv.DictReader(sweep.read_text().splitlines(),delimiter="\t"))
    source=Path("shared/gm_copy.lsrk")
    lines=source.read_text().splitlines()
    assert len(rows)==40
    for row in rows:
        assert row["file"]==str(source) and row["result"]=="refused",row
        assert lines[int(row["line"])-1].strip()==row["source"].strip(),row
    paths=[source,sweep,Path("oracle/test_report.py")]
    paths.extend(Path("shared",f) for f in ["check.sh","suite.py","rows.lsrk","copy_tests.lsrk",
                                            "copy.tsv","copy.rs","portable.mjs","blits.py"])
    paths.extend(sorted(Path("vendor/device/shared").glob("*.lsrk")))
    hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}
    return dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                refused=len(rows),files=hashes)


def verify_sweep():
    import json
    prior=json.loads(Path("shared/copy-proof.json").read_text())
    if prior!=proof():
        raise RuntimeError("Texture copy sweep inputs changed. Refresh the focused replay and sweep.")
    return prior["refused"]
