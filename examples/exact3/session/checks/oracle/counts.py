"""Subtract captured libtest child summaries from an unfiltered Cargo invocation."""
from pathlib import Path
import json
import re
import sys


def normalize(report):
    for phase in ("stock","rung3"):
        for package in ("exact-session", "exact-session-verify"):
            record=report.get(phase,{}).get(package,{})
            if "output" not in record or "nested" in record:
                continue
            # A subprocess test prints its own summary inside the stdout
            # of the failing parent. Cargo ran each suite unfiltered.
            output=record["output"]
            children=re.findall(
                r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
                r"\d+ measured; [1-9]\d* filtered out;",output,re.M)
            names=re.findall(r"^test (.*?) \.\.\. FAILED$",output,re.M)
            if not children:
                continue
            nested=dict(zip(("passed","failed","ignored"),map(sum,zip(*(map(int,row) for row in children)))))
            assert len(names)==nested["failed"]
            for key,number in nested.items():
                record[key]-=number
            for name in names:
                if "cases_failed" in record:
                    record["cases_failed"].remove(name)
            record["nested"]=dict(nested,cases_failed=names)
            print(phase,package,"excluding child summaries",nested,flush=True)
    return report


if __name__=="__main__":
    for name in sys.argv[1:]:
        path=Path(name)
        data=normalize(json.loads(path.read_text()))
        path.write_text(json.dumps(data,indent=2)+"\n")
