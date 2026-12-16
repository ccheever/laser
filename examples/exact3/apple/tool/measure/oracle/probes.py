"""Compare test-only symbol readers. Keep each #[test] body intact."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path

def probes():
    inputs=Path(os.environ["RUST_TREE"]).resolve()/"apple/tool/tests/ratchet_inputs"
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        work=Path(tmp)
        for name in ("probes.lsrk","probes.rs"):
            shutil.copy(Path(__file__).with_name(name),work)
        text=(inputs/"catalogue.rs").read_text()
        text=text[text.index("use std::"):].replace("fn scan(","fn rust_scan(").replace("fn bounded(","fn rust_bounded(")
        text=text.replace("fn u32_formatter(","fn rust_u32_formatter(").replace("if u32_formatter(object_name(","if rust_u32_formatter(object_name(")
        (work/"catalogue.rs").write_text(text)
        text=(inputs/"check.rs").read_text()
        (work/"check.rs").write_text(text[text.index("const INPUT_ROOTS"):text.index("fn input_symbols")].replace("fn input_roots(","fn rust_input_roots("))
        def run(command):
            result=subprocess.run(command,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=20)
            if result.returncode: raise RuntimeError(result.stdout[-2100:])
            return result.stdout
        build=["build","probes.lsrk","--release","--lean","--static-lib","libprobes.a","--emit-abi","abi"]
        output=run([os.environ["LASER"],*build])
        approved,total=map(int,re.search(r"(\d+)/(\d+) CheckIr",output).groups())
        link=["rustc","--edition=2021","--test","-O","probes.rs","-L.","-lstatic=probes","-o","probes"]
        run(link)
        output=run(["./probes"])
        print(output,flush=True)
        assert "6 passed; 0 failed" in output
        return dict(commands=["laser "+" ".join(build)," ".join(link),"./probes"],original=4,extra=2,
                    approved=approved,residual=total-approved)

if __name__=="__main__": print(json.dumps(probes()))

def probe_sweep(work):
    import csv,hashlib
    cache=Path("probe-mutations.json")
    h=hashlib.sha256()
    for tool in (os.environ["LASER"],"rustc"):
        h.update(subprocess.check_output([tool,"--version"]))
    base=Path(os.environ["RUST_TREE"])/"apple/tool/tests/ratchet_inputs"
    for path in [base/"check.rs",base/"catalogue.rs",Path(__file__),Path("oracle/probes.rs"),Path("oracle/probes.lsrk")]:
        h.update(path.read_bytes())
    key=h.hexdigest()
    if cache.exists():
        old=json.loads(cache.read_text())
        if old["hash"]==key and len(old["rows"])==12 and all(r["result"]=="refused" for r in old["rows"]):
            return old
    out=work/"probe.tsv"
    out.unlink(missing_ok=True)
    cmd=["kmutate","oracle/probes.lsrk","--root",".","--jobs","2","--max","12","--seed","19",
         "--run","python3 -B oracle/probes.py"]
    subprocess.run([*cmd,"--out",str(out)],check=True)
    with out.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
    assert len(rows)==12 and all(r["result"]=="refused" for r in rows)
    for r in rows: r.pop("seconds",None)
    result=dict(command=cmd,refused=len(rows),rows=rows,hash=key)
    cache.write_text(json.dumps(result,indent=2)+"\n")
    return result
