"""Harvest calls from a second, instrumented copy of the five original tests."""
from collections import Counter
from pathlib import Path
import gzip
import hashlib
import os
import shutil
import struct

folder = Path(__file__).parent
scratch = Path(os.environ["TMPDIR"])


def capture(run, commands, flags):
    answers = {}
    for name in ("stock", "integrated"):
        root = scratch/name
        logs = scratch/("events_"+name)
        if logs.exists():
            shutil.rmtree(logs)
        logs.mkdir()
        tests=root/"text/engine/tests"
        source=(tests/"walk_and_tight.rs").read_text()
        for method, replacement in (("walk_line_ranges","record_walk"),
                                    ("measure_block","record_block"),
                                    ("tight_width_exact","record_tight")):
            source = source.replace("."+method+"(", "."+replacement+"(")
        for mark in ("self.shape_calls += 1;", "self.calls += 1;"):
            assert source.count(mark)==1
            source=source.replace(mark,mark+"\ntrace_row(&[7,u32::try_from(request.target.start).unwrap(),u32::try_from(request.target.end).unwrap()]);")
        (tests/"walk_trace.rs").write_text(source+"\n"+(folder/"corpus.rs").read_text())
        try:
            log = run("cargo","test","--offline","--locked","-p","exact-text","--release",
                      "--test","walk_trace","--","--include-ignored","--test-threads=1",cwd=root,
                      env=dict(os.environ,WALK_TRACE=str(logs),**(flags if name=="integrated" else {})))
        finally:
            (tests/"walk_trace.rs").unlink()
        commands[-1]=commands[-1].replace("&& ", "&& WALK_TRACE=$TMPDIR/events_"+name+" ")
        assert "5 passed" in log
        answers[name]={p.name:p.read_bytes() for p in sorted(logs.iterdir())}
    assert len(answers["stock"])==5 and answers["stock"]==answers["integrated"]
    raw = bytearray()
    counts = Counter()
    for name, data in answers["stock"].items():
        assert data
        raw.extend(name.encode()+b"\0"+struct.pack("<I",len(data))+data)
        i=0
        while i<len(data):
            tag=struct.unpack_from("<I",data,i)[0]
            counts[("walk","range","outcome","measure","metrics","tight","answer","shape")[tag]]+=1
            i+=4*(5,12,5,5,5,4,3,3)[tag]
        assert i==len(data)
    (scratch/"corpus.bin").write_bytes(raw)
    assert gzip.decompress((folder/"vectors/corpus.gz").read_bytes())==raw
    return dict(events=counts, cases=list(answers["stock"]),sha256=hashlib.sha256(raw).hexdigest())
