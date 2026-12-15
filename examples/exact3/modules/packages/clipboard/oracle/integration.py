from adapter.overlay import install
import csv,hashlib,json,re,shutil
from pathlib import Path

def integrate(source,crate,work,body,cargo):
    def passed(log):
        return sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    def counts(log):
        results=re.findall(r'test result: ok[.] (\d+) passed; 0 failed; (\d+) ignored',log)
        return dict(passed=sum(int(p) for p,_ in results),ignored=sum(int(i) for _,i in results))
    # Compare with the source inventory and wc -l semantics at the pin.
    with Path("coverage.csv").open(newline="") as table:
        rows=list(csv.DictReader(table))
    paths={str(p.relative_to(source.parents[2])):p for p in (source/"src").rglob("*.rs")}
    assert len(paths)==len(rows) and set(paths)=={row["rust_path"] for row in rows}
    tests={}
    inventory={}
    for row in rows:
        path=paths[row["rust_path"]]
        data=path.read_bytes()
        lines=data.count(b"\n")
        assert lines==int(row["rust_lines"]),path
        assert all(Path(k).is_file() for k in row["k_paths"].split()),row
        inventory[path.name]=lines
        if path.name.endswith("tests.rs"):
            assert (row["kind"],row["status"])==("test","replayed")
            tests[path.name]=hashlib.sha256(data).hexdigest()
        else:
            assert row["kind"]=="src" and row["status"]!="replayed"
    assert tests
    shutil.rmtree(crate/'examples',ignore_errors=True)
    # The two borrowed-cap tests both delete the same PID-scoped directory.
    stock=cargo("test","--lib","--","--test-threads=1")
    print("Stock",counts(stock),flush=True)
    reference=cargo("test",pkg="exact-module-registry")
    def tracker():
        examples=crate/"examples"
        examples.mkdir()
        try:
            shutil.copyfile("oracle/tracker.rs",examples/"tracker.rs")
            trace,ns=cargo("run","--release","-q","--example","tracker").rstrip().rsplit("\n",1)
            return trace,dict(json.loads(ns))
        finally:
            shutil.rmtree(examples)
    before,rust_ns=tracker()
    install(crate,work,body)
    after,k_ns=tracker()
    assert before==after and rust_ns.keys()==k_ns.keys()
    print("Tracker median ns",rust_ns,k_ns,flush=True)
    for name,digest in tests.items():
        assert hashlib.sha256((crate/'src'/name).read_bytes()).hexdigest()==digest
    adapted=cargo("test","--","--test-threads=1")
    assert passed(stock)==passed(adapted) and passed(stock) and counts(stock)==counts(adapted)
    print("Adapter",counts(adapted),flush=True)
    registry=cargo("test",pkg="exact-module-registry")
    assert counts(registry)==counts(reference) and counts(registry)["passed"]>0
    assert passed(registry)==passed(reference) and passed(reference)
    print("Registry",counts(registry),flush=True)
    return dict(source_lines=inventory,test_sha256=tests,stock=counts(stock),adapter=counts(adapted),cases=passed(adapted),dependent=counts(registry),
        dependent_stock=counts(reference),dependent_cases=passed(reference),
        tracker=dict(descending_median_ns=dict(stock=rust_ns,adapter=k_ns),samples=5,
        mixed_steps=8192,trace_sha256=hashlib.sha256(before.encode()).hexdigest()))
