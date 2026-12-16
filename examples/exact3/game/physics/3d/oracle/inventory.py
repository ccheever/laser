"""Check the evidence for the exact production closure of every group."""
import csv
import hashlib
import json
import os
from collections import Counter
from pathlib import Path

from join import library
from partition import check

def inventory():
    pin=os.getenv("K_PIN") or os.environ["LASER_PIN"]
    result={"compiler":pin,"exact3":os.environ["EXACT3_PIN"],
            "assignment":check(Path(os.environ["RUST_TREE"])/"game")}
    data={}
    counts=Counter()
    lines=Counter()
    for row in csv.DictReader(Path("GROUPS.tsv").open(),delimiter="\t"):
        name=row["group"]
        folder=Path(name)
        providers=folder/"oracle/providers"
        groups=providers.read_text().split() if providers.exists() else []
        digest=hashlib.sha256(library(groups=groups+[name]).encode()).hexdigest()
        # Provider updates change the closure without changing a group's
        # own files. The lead may reverify that closure in isolation.
        for file in (folder/"evidence.json",folder/"verification.json",
                     Path("shared/verification")/(name+".json")):
            if not file.is_file(): continue
            report=json.loads(file.read_bytes())
            if report["compiler"]==pin and report["exact3"]==result["exact3"] and report["sha256"]==digest:
                break
        else:
            raise AssertionError("No matching group verification for "+name)
        if name=="broad":
            import resident
            kin=resident.source(library(groups=groups+[name]),'families')
            assert hashlib.sha256(kin.encode()).hexdigest()==report["resident"]["families.lsrk"],name
            source=resident.source(library(groups=groups+[name]))
            assert hashlib.sha256(source.encode()).hexdigest()==report["resident"]["resident.lsrk"],name
        assert report["native64"]==report["wasm32"],name
        assert report["three_arm_tests"]>0,name
        vectors={"tables":"tables.txt","features":"features.txt","codec":"codec.hex"} if name=="mesh" else {"vectors":"vectors.txt"}
        harness=Path("oracle") if name=="rotation" else folder/"oracle"
        for key,path in vectors.items():
            raw=(harness/path).read_bytes()
            assert hashlib.sha256(raw).hexdigest()==report[key+"_sha256"],name
        data[name]=dict(path=str(file),sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
                        production=digest,three_arm_tests=report["three_arm_tests"],
                        mode=report.get("mode","group"),sites_per_target=report["native64"])
        for r in csv.DictReader((folder/"coverage.csv").open()):
            counts[r["rung"]]+=1
            lines[r["rung"]]+=int(r["rust_lines"])
    result.update(groups=data,three_arm_tests=sum(item["three_arm_tests"] for item in data.values()),
                  coverage={str(i):dict(files=counts[str(i)],lines=lines[str(i)]) for i in range(5)})
    assert sum(counts.values())==result["assignment"]["files"]
    assert sum(lines.values())==result["assignment"]["lines"]
    return result

if __name__=="__main__":
    result=inventory()
    Path("inventory.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result["three_arm_tests"],result["coverage"])
