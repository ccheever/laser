"""Verify the pinned sweep receipts and newest published base, by content."""
from pathlib import Path
import hashlib, csv, json, os, platform, shutil, subprocess
import toolchain
here=Path(__file__).resolve().parent
group=here.parent
root=group.parent
def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()
def digest(p):
    return hash_bytes(p.read_bytes())
def combine(paths):
    return hash_bytes(''.join(str(p.relative_to(root))+'\0'+digest(p)+'\n' for p in sorted(paths)).encode())

def newest(base):
    return max((p for p in base.iterdir() if p.is_dir() and p.name.isdecimal()),key=lambda p:int(p.name))

def validate():
    shipped=newest(root/"vendor/base/snapshot")
    upstream=root/"../../base/snapshot"
    distribution=newest(upstream) if upstream.exists() else None
    manifest=json.loads((root/"oracle/base.json").read_text())
    files={str(p.relative_to(shipped)):digest(p) for p in shipped.parent.parent.rglob("*") if p.is_file()}
    assert files.keys()==manifest.keys()
    for name,value in sorted(files.items()):
        expected=digest(distribution/name) if distribution else manifest[name]
        assert value==expected, "refresh base "+name
        print((shipped/name).relative_to(root),"equals base",(distribution or shipped).name,flush=True)
    return dict(snapshot=(distribution or shipped).name,files=files)

def receipt(identity=None):
    laser=shutil.which(os.environ["LASER"])
    if identity is None:
        identity=toolchain.compiler(lambda *args:subprocess.check_output(args,text=True),laser)
    vendor=combine(p for p in (root/"vendor").rglob("*") if p.is_file())
    from run import code
    shared=hash_bytes(code().encode())
    common=combine([root/"shapes/oracle/provider.py",root/"oracle/focus.py",root/"oracle/test_report.py",
                    here/"inputs.py",here/"run.py",here/"counter_fault.py",here/"counters.py",
                    here/"overflow.inc",here/"scope_empty.rs",here/"grammar.rs",
                    here/"contracts.inc",here/"contracts.py",here/"contract_fault.py"])
    traces=list(csv.DictReader((here/"mutation-traces.tsv").open(),delimiter="\t"))
    summary=list(csv.DictReader((here/"sweeps.tsv").open(),delimiter="\t"))
    sources=(group/"SOURCES.txt").read_text().splitlines()
    assert [r["file"] for r in summary]==sources
    units={}
    for row in summary:
        name=row["file"]
        runs=[r for r in traces if r["file"]==name]
        failures=sum(r["result"]=="refused" for r in runs)
        assert len(runs)==int(row["seeded"])==failures+int(row["survived"]) and failures==int(row["refused"])
        assert int(row["survived"])==int(row["refused_after_new_tests"])+int(row["equivalent"])
        assert all(r["result"] in ("refused","SURVIVED") for r in runs)
        unit=Path(name).stem
        test=here/({"holders":"holder","marks":"visit"}.get(unit,unit)+"_tests.lsrk")
        data=dict(source=digest(group/name),trace=hash_bytes(json.dumps(runs,sort_keys=True).encode()))
        if test.exists():
            data.update(tests=digest(test),script=digest(here/"row_sweep.py"))
        else:
            data.update(script=digest(here/"sweep.py"))
        units[name]=data
    # Inventory the current build separately from historic trace inputs.
    # The provenance of each reused sweep is recorded in research.md.
    return dict(pin=identity["pin"],compiler=digest(Path(laser)),compiler_source=identity["source"],
                host=[platform.system(),platform.machine()],
                vendor=vendor,shared=shared,scripts=common,units=units,
                aggregate=combine([group/"SOURCES.txt",group/"mutation-survivors.tsv",here/"sweeps.tsv",
                   here/"rechecks.txt",here/"recheck.py",here/"empty.rs",here/"vectors.txt",
                   *here.glob("*.lsrk")]),
                trials=len(traces),refused=sum(int(r["refused"])+int(r["refused_after_new_tests"]) for r in summary),
                equivalent=sum(int(r["equivalent"]) for r in summary))

def verify(identity=None):
    actual=receipt(identity)
    saved=json.loads((here/"receipts.json").read_text())
    # The archived sweep binary is host-specific. Cross-host checks
    # require the same source tree and commit. Never relabel a sweep.
    if actual["host"]!=saved["host"]:
        assert actual["compiler_source"]==saved["compiler_source"]
        print("Historical sweep binary for", *saved["host"], "verified by source and pin",flush=True)
        for field in ("host","compiler"):
            del actual[field],saved[field]
    assert actual==saved,[k for k in actual if actual[k]!=saved.get(k)]
    return {k:actual[k] for k in ("pin","trials","refused","equivalent")}
