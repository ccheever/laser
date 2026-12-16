"""Compile the fixed Rust driver once. Only K and the final link vary per fault."""
import csv
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
from receipts import flow, oracle, scratch, units, samples, common, sample


def driver(name):
    unit = units[name]
    src = "store" if name=="item_owner" else "pages"
    rust = (oracle/(src+".rs")).read_text().replace(
        "fn main() {", '#[no_mangle]\npub extern "C" fn test_flow() {')
    # The lead appends the store crate to the paragraph ABI for staging.
    # The standalone driver needs only the paragraph session.
    binding = (scratch/unit/(unit+".rs")).read_text().split('#[path="../store')[0]
    rust = rust.replace('include!(concat!(env!("TMPDIR"), "/'+unit+'/'+unit+'.rs"));',binding)
    (scratch/"fixed.rs").write_text(rust)
    (scratch/"fixed.c").write_text("extern void test_flow(void); int main(void) { test_flow(); }\n")
    subprocess.run(["rustc","--edition=2021","--crate-type=staticlib","-O","fixed.rs",
                    "-o","libfixed.a"], cwd=scratch, check=True)


def fast(name):
    unit = units[name]
    before = (Path(os.environ["FLOW_REFERENCE"])/(name+".lsrk")).read_text()
    after = (flow/(name+".lsrk")).read_text()
    joined = (scratch/(unit+".lsrk")).read_text()
    if name in ("paragraph","publish","views","access"):
        import re
        def fragment(body):
            body = re.sub(r'^from "[^"]+" import .+$', '', body, flags=re.M)
            if name!="access":
                body = re.sub("^@export_abi\n", "", body, flags=re.M).replace("pub fn ", "fn ")
            return body
        if name=="paragraph":
            joined = (scratch/"audit_tests.lsrk").read_text()
        else:
            prefix = "publish" if name=="publish" else "paragraph"
            joined = joined.split(f"pub fn test_te_{prefix}_1()")[0]
        before,after=fragment(before),fragment(after)
        assert joined.count(before)==1
        Path("fast.lsrk").write_text(joined.replace(before,after))
        subprocess.run([os.environ["LASER"],"test","fast.lsrk","--target=native64",
                        "--native-timeout-ms","15000"],check=True,timeout=45)
        return
    assert joined.count(before)==1
    Path(unit+".lsrk").write_text(joined.replace(before,after))
    owner = "TeItemsOwner" if name=="item_owner" else "TeFlowOwner"
    subprocess.run([os.environ["LASER"],"build",unit+".lsrk","--owner",owner,"--lean",
                    "--release","--emit-abi",unit,"--static-lib","libmutant.a"],check=True)
    libs = ["-liconv", "-framework", "Security", "-framework", "CoreFoundation"] if platform.system()=="Darwin" else ["-ldl","-lpthread","-lm"]
    subprocess.run(["clang",scratch/"fixed.c",scratch/"libfixed.a","libmutant.a",*libs,"-o","fast"],check=True)
    subprocess.run([flow/"fast"],cwd=scratch,check=True,timeout=25)


def main():
    if os.getenv("KMUTATE_ROOT"):
        fast(sys.argv[1])
        return
    import check as q
    pin = q.compiler_pin()
    assert "git="+pin in q.run(q.laser,"--version")
    path = samples/"inputs.json"
    data = json.loads(path.read_text())
    env = common(pin)
    previous = data["samples"] if data["environment"]==env else {}
    for name in sys.argv[1:] or units:
        old = previous.get(name)
        if old and old==sample(name,old["fast"]):
            print("Unchanged",name,flush=True)
            continue
        unit = units[name]
        command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/'
        full = command+"sweep.py "+name
        if name in ("owner","item_owner"):
            joined = (q.paragraph.source() if name=="owner" else q.item_cases.store_source())
            assert (scratch/(unit+".lsrk")).read_text()==joined+"\n"+(flow/(name+".lsrk")).read_text()
            driver(name)
        if name in ("owner","item_owner","paragraph","publish","views","access"):
            cheap = command+"sample.py "+name
        else:
            cheap = full
        report = samples/("sweep-"+name+".tsv")
        result = subprocess.run(["kmutate",name+".lsrk","--root",".","--seed","1","--jobs","2",
                                 "--max","40","--fast",cheap,"--run",full,"--out",scratch/report.name],
                                cwd=flow,env=dict(os.environ,FLOW_REFERENCE=str(flow)))
        if result.returncode not in (0,1):
            result.check_returncode()
        with (scratch/report.name).open() as f:
            rows = list(csv.DictReader(f,delimiter="\t"))
        assert 0<len(rows)<=40 and pin==q.compiler_pin()
        assert all(row["result"] in ("refused","SURVIVED") for row in rows)
        report.write_bytes((scratch/report.name).read_bytes())
        previous[name]=sample(name,True)
        path.write_text(json.dumps(dict(environment=env,samples=previous),indent=2)+"\n")
        if result.returncode:
            raise SystemExit("Check surviving mutations for "+name)


if __name__=="__main__":
    main()
