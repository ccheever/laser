"""Count unfiltered Cargo summaries separately from libtest children."""
import re


def totals(stdout):
    summary=(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; "
             r"\d+ measured; (\d+) filtered out;")
    # Child status lines can interleave with the parent's ongoing tests.
    # Associate each final failure list with the summary immediately below
    # it, preserving duplicates. Require every failure to be accounted for.
    names={False:[],True:[]}
    for match in re.finditer(r"^failures:\n((?:    [^\n]+\n)+)\n"+summary,stdout,re.M):
        cases,status,_,failed,_,filtered=match.groups()
        lines=cases.splitlines()
        assert status=="FAILED" and len(lines)==int(failed)
        names[filtered!="0"].extend(line.strip() for line in lines)
    rows=re.findall(summary,stdout,re.M)
    def counts(child):
        group=[row for row in rows if (row[-1]!="0")==child]
        result={key:sum(int(row[i]) for row in group)
                for i,key in enumerate(("passed","failed","ignored"),1)}
        result["cases_failed"]=sorted(names[child])
        assert result["failed"]==len(names[child])
        return result
    result=counts(False)
    if any(row[-1]!="0" for row in rows):
        result["nested"]=counts(True)
    return result
