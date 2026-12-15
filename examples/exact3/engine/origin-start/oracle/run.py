"""Build the portable code and exercise both sides of the real host interface."""
import csv
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

import faults
import integrate
import replay

S = Path(os.environ["S"])
L = os.environ["LASER"]
O = Path("oracle")
tree = S/"tree"
crate = tree/"engine/origin-start"
mode = sys.argv[1] if len(sys.argv)>1 else "all"
files = ["path", "refused", "account", "launch", "run"]
commands = []
targets = {"harvest": ("OST_ROWS", "vectors.tsv"), "reasons": ("OST_REASONS", "reasons.tsv"),
           "state": ("OST_STATE", "state.tsv")}


def run(rung, args, cwd=None):
    command = " ".join(map(str,args)).replace(str(S),"$S").replace(L,"$LASER")
    print(command,flush=True)
    log = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    row = dict(rung=rung, command=command, exit=log.returncode)
    commands.append(row)
    if log.returncode:
        (S/"failure.log").write_text(log.stdout)
        print(log.stdout[-4000:])
        sys.exit(1)
    if args[:2]==["cargo","test"] and "--no-run" not in args:
        counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log.stdout)
        row["passed"]=sum(int(p) for p,_ in counts)
        row["ignored"]=sum(int(i) for _,i in counts)
        assert row["passed"]>0
    return log.stdout


def coverage():
    root=Path(os.environ["RUST_TREE"])
    paths=sorted(p for folder in ("src","tests")
                 for p in (root/"engine/origin-start"/folder).rglob("*.rs"))
    rows=list(csv.DictReader(Path("coverage.csv").open()))
    assert sorted(r["rust_path"] for r in rows)==[str(p.relative_to(root)) for p in paths]
    for row in rows:
        p=root/row["rust_path"]
        assert int(row["rust_lines"])==p.read_bytes().count(b"\n"),p
        assert row["status"]==("replayed" if "tests" in p.relative_to(root).parts else "complete")
        assert all(Path(k).is_file() for k in row["k_paths"].split())
    return dict(files=len(rows),lines=sum(int(row["rust_lines"]) for row in rows))


def mirror():
    r = Path(os.environ["RUST_TREE"])
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(r,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    for rel in ["engine/origin-start","auth/door"]:
        for path in (r/rel).rglob("*.rs"):
            assert (tree/path.relative_to(r)).read_bytes()==path.read_bytes()


def compare(path,actual):
    expected=path.read_bytes()
    if path.name=="cases.txt" and platform.system()=="Linux":
        # Additional Linux-only test of the strace parser, with no startup call.
        extra=b"case accounts::work::trace_resolves_failed_and_directory_opens_separately_from_listings\n"
        assert actual.count(extra)==1
        actual=actual.replace(extra,b"")
    if mode=="harvest":
        (S/path.name).write_bytes(actual)
        return
    assert actual==expected, f"oracle drift in {path}, see {S/path.name}"


def observe(label):
    cases=integrate.probes(tree,S,run)
    (S/"cases.txt").write_text(cases)
    commands[-1]["provider"]=label
    compare(O/"cases.txt",cases.encode())
    tests=["boundaries","product","selected_directory","single_answer","start_sites","wide_message","wide_path"]
    result=run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test","state",
                  "--","--exact",*tests],tree)
    assert test_results(result)==[(name,"ok") for name in tests]
    commands[-1]["provider"]=label
    for name,(key,vectors) in targets.items():
        os.environ[key]=str(S/vectors)
        target="harvest" if name=="harvest" else "harvest_"+name
        (S/vectors).unlink(missing_ok=True)
        run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test",name,
               "--","--exact",target],tree)
        commands[-1].update(provider=label,vectors=len((S/vectors).read_text().splitlines()))
        compare(O/vectors,(S/vectors).read_bytes())


def harness():
    data=crate/"tests/data"
    data.mkdir(exist_ok=True)
    (data/"cases.rs").write_text((crate/"tests/start/refusals.rs").read_text()+
        "\npub fn inputs() -> Vec<(Why, Retry, String)> { cases() }\n")
    shutil.copyfile(O/"adapter/tags.rs",data/"tags.rs")
    for name in targets:
        shutil.copyfile(O/(name+".rs"),crate/"tests"/(name+".rs"))


def library(source):
    lib=S/"ost.lsrk"
    lib.write_text(source)
    proof=json.loads(run(1,[L,"verify",lib,"--lean","--json"]))
    assert proof["ok"] and proof["lean_certify_ok"]
    run(1,[L,"build",lib,"--release","--lean","--emit-abi",S,"--static-lib",S/"libost.a"])
    approved=proof["lean_approved_sites"]
    return dict(approved=approved,residual=proof["lean_total_sites"]-approved)


def parity(source):
    test=S/"replay.lsrk"
    test.write_text(source+'\n'+replay.paths()+replay.reasons()+replay.state()+replay.cases())
    n=test.read_text().count("pub fn test_ost_")
    if mode!="mutant":
        log=run(2,[L,"test",test])
        print(log[-300:])
        assert f"{n}/{n} passed (Native -O3 == ASan/UBSan == Pilot)" in log
        commands[-1]["passed"]=n
    info=run(2,[L,"build",test,"--release","--target=wasm32","--lean","-o",S/"replay.wasm"])
    approved,total=map(int,re.search(r"LEAN (\d+)/(\d+)",info).groups())
    commands[-1].update(approved=approved,residual=total-approved)
    print(run(2,["node",O/"wasm.js",S/"replay.wasm",str(n)]))
    commands[-1]["passed"]=n
    return n


packages={"exact-origin-start":"engine/origin-start","exact-auth-door":"auth/door"}
stock={}


def test_results(log):
    tests=sorted(re.findall(r"^test (.+?) \.\.\. (ok|ignored)",log,re.M))
    assert tests and len(tests)==commands[-1]["passed"]+commands[-1]["ignored"]
    return tests


def reference():
    for package in packages:
        result=run(2,["cargo","test","--locked","--offline","-p",package],tree)
        commands[-1]["provider"]="Rust"
        stock[package]=test_results(result)
        (S/(package+"-rust.log")).write_text(result)


def generated():
    data=crate/"tests/data/reference"
    shutil.copytree(Path(os.environ["RUST_TREE"])/"engine/origin-start/src",data)
    test=crate/"tests/generated.rs"
    shutil.copyfile(O/"generated.rs",test)
    try:
        log=run(2,["cargo","test","--locked","--offline","-p","exact-origin-start","--test","generated",
                   "--","--nocapture"],tree)
        row=re.search(r"generated (\d+) (\d+) (\d+) (\d+) (\d+)",log)
        seed,valid,relative,key,messages=map(int,row.groups())
        assert valid+relative+key==messages>=1_000_000
        commands[-1].update(seed=seed,valid=valid,relative=relative,invalid_key=key,messages=messages)
        print(row[0],flush=True)
    finally:
        test.unlink()
        shutil.rmtree(data)


def integrated():
    integrate.install(tree,S)
    observe("K adapter")
    generated()
    import skip
    rejected=skip.exercise(tree,S,run)
    commands[-1].update(skipped_entries=rejected,refused=len(rejected))
    for name in targets:
        (crate/"tests"/(name+".rs")).unlink()
    shutil.rmtree(crate/"tests/data")
    for package,folder in packages.items():
        for p in (tree/folder/"tests").rglob("*.rs"):
            assert p.read_bytes()==(Path(os.environ["RUST_TREE"])/p.relative_to(tree)).read_bytes()
        result=run(3,["cargo","test","--locked","--offline","-p",package],tree)
        commands[-1]["provider"]="K adapter"
        (S/(package+".log")).write_text(result)
        assert test_results(result)==stock[package],package
        print(package,commands[-1]["passed"],flush=True)


def mutations():
    report=[]
    def identity(row):
        return tuple(row[k] for k in ("file","line","was","became"))
    with Path("mutation-survivors.tsv").open() as ledger:
        equivalents={identity(r):r["reason"] for r in csv.DictReader(ledger,delimiter="\t")}
    for name in files:
        path=S/(name+".tsv")
        info=run(2,["kmutate",name+".lsrk","--root",".","--run","./check.sh mutant",
                    "--max","40","--seed","1","--jobs","2","--out",path])
        print(info[-700:],flush=True)
        rows=list(csv.DictReader(path.open(),delimiter="\t"))
        assert len(rows)==40,info
        refused=sum(row["result"]=="refused" for row in rows)
        for row in rows:
            if row["result"]!="refused":
                assert row["result"]=="SURVIVED" and equivalents.pop(identity(row),None),row
            report.append("\t".join(row[k] for k in ("file","line","was","became","result")))
        commands[-1].update(refused=refused,equivalent=len(rows)-refused)
    assert not equivalents,equivalents
    (S/"mutation-results.tsv").write_text("file\tline\twas\tbecame\tresult\n"+"\n".join(report)+"\n")


def main():
    assert mode in ("all","bench","harvest","k","mutant","integration")
    paths=["vendor/store/api/store.lsrk","vendor/engine/api/model.lsrk"]+[f+".lsrk" for f in files]
    source='\n'.join(Path(p).read_text() for p in paths)
    if mode=="mutant":
        parity(source)
        return
    proof=library(source)
    if mode=="k":
        parity(source)
        return
    inventory=coverage()
    mirror()
    if mode=="bench":
        import bench
        bench.measure(crate,tree,S)
        return
    if mode!="harvest": reference()
    harness()
    observe("Rust")
    count=parity(source)
    if mode=="harvest": return
    if mode=="integration":
        integrated()
        return
    semantic=faults.exercise(L,S,count)
    commands.append(dict(rung=2,command="oracle/faults.py: laser build --release --target=wasm32 --lean + node oracle/wasm.js",refused=len(semantic),by=semantic))
    integrated()
    mutations()
    exact=os.environ["EXACT3_PIN"]
    if (Path(os.environ["RUST_TREE"])/".git").exists():
        assert subprocess.check_output(["git","rev-parse","HEAD"],cwd=os.environ["RUST_TREE"],text=True).strip()==exact
    evidence=dict(host=platform.platform(),compiler=os.environ["K_PIN"],exact3=exact,
                  compiler_sha256=hashlib.sha256(Path(L).read_bytes()).hexdigest(),
                  rustc=run(1,["rustc","--version"]).strip(), commands=commands, parity=count,
                  coverage=inventory, lean=proof, vectors={p:len((O/p).read_text().splitlines()) for _,p in targets.values()},
                  source_sha256=hashlib.sha256(source.encode()).hexdigest())
    assert evidence["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
    (S/"evidence.json").write_text(json.dumps(evidence,indent=2)+'\n')


main()
