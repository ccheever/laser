"""Balance and revision traces through the public dependent API."""
from pathlib import Path
import hashlib
import os
import re
from run import scratch
from runtime_calls import verify

def check(run, commands, staged, flags):
    traces=[]
    for work in [scratch/"stock",staged]:
        example=work/"text/balance/tests/edit_transactions.rs"
        example.parent.mkdir(exist_ok=True)
        example.write_bytes(Path(__file__).with_name("transactions.rs").read_bytes())
        try:
            env=dict(os.environ, **(flags if work==staged else {}))
            log=run("cargo","test","--locked","--offline","-p","exact-text-balance",
                    "--test","edit_transactions","--","--nocapture",env=env,cwd=work)
            traces.append(re.findall(r"^EDIT .+$",log,re.M))
        finally:
            example.unlink()
    assert len(traces[0])==18 and traces[0]==traces[1]
    observed={p.name for p in (scratch/"called").iterdir()}
    extra={"te_edit_cache_balance","te_edit_cache_policy"}
    verify(extra,observed)
    for symbol in extra:
        try:
            verify(extra,observed-{symbol})
        except RuntimeError:
            continue
        raise AssertionError(symbol)
    import runpy
    compiled=runpy.run_path(str(Path(__file__).with_name("controls.py")))["controls"](run,staged)
    return dict(generated=generated(run,staged,flags),adapter_controls=compiled,receipts=receipt_trace(run,staged,flags),missing_return_refused=sorted(extra),transactions=len(traces[0]),sha256=hashlib.sha256("\n".join(traces[0]).encode()).hexdigest())

def receipt_trace(run,staged,flags):
    from collections import Counter
    import gzip
    result=[]
    hook=Path(__file__).with_name("trace.rs").read_text()
    for work in [scratch/"stock",staged]:
        p=work/"text/engine/src/edit.rs"
        original=p.read_text()
        trace=work/"receipts"
        if trace.exists(): trace.unlink()
        try:
            name="    pub fn apply_in_environment("
            assert original.count(name)==1
            p.write_text(original.replace(name,hook+"    fn te_checked_edit("))
            env=dict(os.environ,TE_TRACE=str(trace),**(flags if work==staged else {}))
            log=run("cargo","test","--locked","--offline","-p","exact-text",
                "--test","inline_edits","--test","streaming_edits","--",
                "--include-ignored","--test-threads=1",env=env,cwd=work)
            assert "4 passed; 0 failed" in log and "7 passed; 0 failed" in log
            result.append(trace.read_bytes())
        finally:
            p.write_text(original)
    assert result[0]==result[1]
    cases=Counter(line.split("\t")[0] for line in result[0].decode().splitlines())
    assert sum(cases.values())>=9000
    recorded=Path(__file__).with_name("vectors")/"receipts.tsv.gz"
    (scratch/recorded.name).write_bytes(gzip.compress(result[0],mtime=0))
    assert gzip.decompress(recorded.read_bytes())==result[0]
    return dict(cases=dict(cases),total=sum(cases.values()),sha256=hashlib.sha256(result[0]).hexdigest())

def generated(run,staged,flags):
    # The stock implementation and the staged adapter share the same
    # caller's Items and layout types in this test-only module.
    from workspace import prepare
    stock=prepare("generated")
    p=stock/"text/engine/src/edit/source.rs"
    (stock/"layout/api/src/percentage.rs").write_bytes((staged/"layout/api/src/percentage.rs").read_bytes())
    body=(staged/"text/engine/src/edit/source.rs").read_text()
    p.write_text(p.read_text()+"\n#[cfg(test)] mod generated_k {\n"+body+"\n}\n"+
                 Path(__file__).with_name("generated.rs").read_text())
    (stock/"text/engine/build.rs").write_bytes((staged/"text/engine/build.rs").read_bytes())
    log=run("cargo","test","--locked","--offline","--release","-p","exact-text",
            "--lib","te_generated_edits","--","--nocapture",env=dict(os.environ,**flags),cwd=stock)
    row,=re.findall(r"EDIT_GENERATED (\d+) (\d+) (\d+) (\d+) (\d+)",log)
    n,rejected,windows,invalid,wide=map(int,row)
    assert wide==n and n>=1000000 and rejected>0 and windows==2*n and invalid==128
    return dict(seed=29,cases=n,wide_splices=wide,refusals=rejected,windows=windows,invalid_single_byte_str=invalid)
