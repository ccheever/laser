"""Replay only the surviving edits with additional three-arm witnesses."""
import csv, os, subprocess
from pathlib import Path

s = Path(os.environ["S"])
base = (s/"route.lsrk").read_text() + Path("shared/route_table.lsrk").read_text() + Path("oracle/guards.lsrk").read_text()
target = s/"followup.lsrk"
def run(text, tag):
    target.write_text(text)
    result = subprocess.run([os.environ["LASER"],"test",target],capture_output=True,text=True,timeout=120)
    log = result.stdout + result.stderr
    (s/("follow-"+tag+".log")).write_text(log)
    return result.returncode,log

code, log = run(base,"baseline")
assert code==0 and "3/3 passed" in log,log
for stem, test, lines in [("runner","runner_edges",{31,52,75,90}),("route_table","shared_edges",{24,36,38,93,115})]:
    with Path("oracle/sweeps/"+stem+".tsv").open() as f:
        for row in csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE):
            line=int(row["line"])
            if row["result"]!="SURVIVED" or line not in lines:
                continue
            source=Path(row["file"]).read_text()
            original=source.splitlines(keepends=True)
            text=original[line-1]
            assert text.strip()==row["source"] and base.count(source)==1
            old,new=row["was"],row["became"]
            # The seed-1 edits on lines 24 and 38 change the first and
            # second 'or', respectively. The TSV omits column numbers.
            if stem=="route_table" and line==38:
                at=text.rindex(old)
            else:
                at=text.index(old)
            original[line-1]=text[:at]+new+text[at+len(old):]
            tag=f"{stem}-{line}"
            code,log=run(base.replace(source,"".join(original)),tag)
            assert code and f"FAIL test_route_{test}:" in log,(tag,log[:500])
            print(tag,"refused by test_route_"+test,flush=True)
            lines.remove(line)
    assert not lines,lines
