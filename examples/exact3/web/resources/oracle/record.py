"""Combine measurements after independently scheduled checks finish."""
import csv, json, os
from pathlib import Path as P

def record():
    path=P("evidence.json")
    report=json.loads(path.read_text())
    assert report["compiler_pin"]==os.environ["K_PIN"]
    assert report["rust_pin"]==os.environ["EXACT3_PIN"]
    audit=P("oracle/mutations")
    pins=json.loads((audit/"pins.json").read_text())
    rows={}
    for source in sorted(P(".").glob("*.lsrk")):
        with (audit/(source.stem+".tsv")).open() as inp:
            faults=list(csv.DictReader(inp,delimiter="\t"))
        rows[source.name]=dict(pin=pins[source.stem],seeded=len(faults),
                               refused=sum(f["result"]=="refused" for f in faults))
    report["audit"]=dict(command="./check.sh audit",seed=1,max_per_source=1,files=rows)
    report["integration"]=dict(command="./check.sh integrate",
                               outcomes=json.loads(P("integration.json").read_text()))
    receipt=P("oracle/seam-results.json")
    if receipt.exists():
        result=json.loads(receipt.read_text())
        if all(result[k]==report[k] for k in ('compiler_pin','rust_pin','rustc')):
            report['seam_comparison']=result
    path.write_text(json.dumps(report,indent=2)+"\n")

if __name__=="__main__": record()
