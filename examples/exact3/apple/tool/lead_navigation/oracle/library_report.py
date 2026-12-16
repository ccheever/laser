"""Capture diagnostics written before libtest emits the named failure list."""
from pathlib import Path
import json
import os
import re


def enrich(work,report):
    joined=work/"joined"
    for mode in ("stock","linked"):
        result=report[mode]
        text=(joined/(mode+"-library.log")).read_text().replace(str(work),"<work>")
        # An external compiler can interrupt a line after 'test ...'.
        # Use the final name list rather than depending on that line.
        tail=text.rsplit("\nfailures:\n",1)[-1].split("\ntest result:",1)[0]
        if result["failed"]:
            names=[line.strip() for line in tail.splitlines() if line.strip()]
            if len(names)!=result["failed"]:
                raise ValueError(f"Missing failure names in {mode}")
            result["failures"]=names
        result["tool_output"]=[line.strip() for line in text.splitlines()
            if re.search(r"xcrun: error:|ld: library .* not found|clang: error:|^error: failed to run custom build",line)]
    report["selection_audit"]=json.loads((joined/"selection-bodies.json").read_text())
    report["same_failures"]=report["stock"].get("failures",[])==report["linked"].get("failures",[])


if __name__=="__main__":
    work=Path(os.environ["AT_WORK"])
    path=work/"linked-libraries.json"
    report=json.loads(path.read_text())
    enrich(work,report)
    path.write_text(json.dumps(report,indent=2)+"\n")
