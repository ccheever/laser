"""Run the original targeted controls against the unchanged API subgraph."""
from pathlib import Path
import json
import os
import re

def run(native):
    import check
    import verify
    paths=Path("order").read_text().splitlines()
    source="\n".join(Path(p).read_text() for p in paths
                     if p not in ("decode.lsrk","schema.lsrk","wire.lsrk") and not p.startswith("vendor/base/006/"))
    source=re.sub(r"^(?:  )+",lambda m:"\t"*(len(m[0])//2),source,flags=re.M)
    rows=list(map(json.loads,Path("oracle/vectors.jsonl").read_text().splitlines()))
    tests=check.replay(rows)+"\n"+check.unit_tests()+check.probes()
    # The caller's environment carries the probed SDK and sanitizer shim.
    return verify.negative(source,tests,native)

if __name__=="__main__":
    import check
    print(run(check.native))
