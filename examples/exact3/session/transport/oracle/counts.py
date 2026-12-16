"""Count unfiltered Cargo summaries separately from libtest children."""
from collections import Counter
import re


def totals(stdout, selected=False):
    rows=re.findall(
        r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
        r"\d+ measured; (\d+) filtered out;", stdout,re.M)
    if selected:
        # The explicit --ignored run has one parent, with ordinary cases filtered.
        assert len(rows)==1
    full=[row for row in rows if selected or row[-1]=="0"]
    children=[row for row in rows if not selected and row[-1]!="0"]
    keys=("passed","failed","ignored")
    def sum_rows(group):
        return {key:sum(int(row[i]) for row in group) for i,key in enumerate(keys)}

    result=sum_rows(full)
    failed=re.compile(r"^test (.*?) \.\.\. FAILED$",re.M)
    names=Counter(failed.findall(stdout))
    if children:
        # A passing child may print directly. A failing child's libtest
        # output is also captured in the parent failure diagnostics.
        child=sum_rows(children)
        blocks=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",stdout,re.S)
        child["cases_failed"]=sorted(failed.findall("\n".join(blocks)))
        assert child["failed"]==len(child["cases_failed"])
        names.subtract(child["cases_failed"])
        result["nested"]=child
    result["cases_failed"]=sorted(names.elements())
    assert result["failed"]==len(result["cases_failed"])
    return result
