"""Re-run the committed differential in the independent kmutate copy."""
import os
import resource
# Bound runaway optimized and sanitizer children of a nonterminating mutant.
resource.setrlimit(resource.RLIMIT_CPU, (8,10))
from pathlib import Path
import tempfile
import check

name=os.environ['CE_DRAW_MODULE']
check.mode="test"
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as output:
    check.work=Path(output)
    rows=Path("oracle/vectors.txt").read_text().splitlines()
    extra=[r for r in rows if r.split()[0] not in ("new","select","resource","clock","flight","whole")]
    if name.startswith("retained/") or name=="actions":
        driver=check.owners.stage(check.work,Path(name).name,True)
        print(check.run([check.laser,"test",driver]))
        raise SystemExit(0)
    if name=="oracle/adapter/values":
        driver=check.work/"mutant.lsrk"
        driver.write_text(check.deps.select("values",audit=False)+"\n"+check.values.cases())
        print(check.run([check.laser,"test",driver]))
        raise SystemExit(0)
    if name=="events":
        tests=""
    elif name=="draw_controls":
        tests=check.probes()
    elif name=="draw_resources":
        tests=check.resources()
    elif name=="draw_records":
        tests=check.records.records(extra)
    elif name=="inputs":
        tests=""
    else:
        tests=check.replay()+check.flight.flight(rows)
    private=Path("oracle")/(name+"_tests.lsrk")
    if private.exists():
        tests+="\n"+private.read_text()
    driver=check.work/"mutant.lsrk"
    prelude=Path("draw_resources.lsrk").read_text()+"\n" if name=="draw_controls" else ""
    if name=="events": prelude=Path("drawing.lsrk").read_text()+"\n"
    driver.write_text(prelude+Path(name+".lsrk").read_text()+"\n"+tests)
    print(check.run([check.laser,"test",driver]))
