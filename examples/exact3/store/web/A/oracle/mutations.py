"""Select seeded mutations by suite and demand a failing replay, not a build error."""
import csv
from pathlib import Path
import re
from fault import cases, subset


def seeds(shared, raw, vectors):
    suites = set(re.findall(r"pub fn test_sw_(\w+)_\d+\(",vectors))
    found=set()
    for path in (shared/"mutations.tsv",Path("oracle/seeds.tsv")):
        for suite,name,old,new in csv.reader(path.read_text().splitlines(),delimiter="\t"):
            if path.parent==shared and suite not in suites:
                continue
            assert name not in found and old in raw and suite in suites, (suite,name,old)
            found.add(name)
            tests=cases(vectors,[suite])
            body=subset(raw,tests)
            assert old in body.split("@export_abi")[0], name
            # CRC-32C and IEEE have identical cursor transitions. Restrict
            # the two shared expressions to the requested IEEE function.
            if name in ("ieee_index","ieee_complete"):
                head, sep, tail = body.partition("pub fn sw_a_ieee_next(")
                assert sep and old in tail.split("@export_abi")[0]
                body = head + sep + tail.replace(old,new,1)
            else:
                body = body.replace(old,new,1)
            yield name, suite, body


def check(run,shared,program,vectors,d,laser,info):
    info["rejected"]=[]
    for name,suite,source in seeds(shared,program,vectors):
        src=d/f"fault_{name}.lsrk"
        wasm=src.with_suffix(".wasm")
        src.write_text(source)
        run("rung2",laser,"build",src,"--target=wasm32","--dev","--lean",
            "--wasm-ld-arg","-zstack-size=1048576","-o",wasm)
        failed=run("rung2","node","oracle/refuse.js",wasm,fail=True)
        assert failed.strip().startswith("laser_test_sw_"+suite+"_"), (name,failed)
        info["rejected"].append(dict(name=name,suite=suite,test=failed.strip()))
    print("Mutations refused",len(info["rejected"]),flush=True)
