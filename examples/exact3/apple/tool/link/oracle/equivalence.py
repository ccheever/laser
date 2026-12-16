"""Only exact, explained survivors on the tested source are equivalent."""
from pathlib import Path
import csv

def summarize(results):
    with Path("mutation-survivors.tsv").open() as file:
        records=list(csv.DictReader(file,delimiter="\t"))
    known={(r["sha256"],r["file"],r["line"],r["was"],r["became"],r["source"])
           for r in records if r["reason"]}
    summary={}
    for name,result in results.items():
        rows=list(csv.DictReader(result["rows"],delimiter="\t"))
        equivalent=0
        for row in rows:
            key=(result["sha256"],name,row["line"],row["was"],row["became"],row["source"])
            if row["result"]=="SURVIVED" and key in known:
                equivalent+=1
        summary[name]=dict(sampled=len(rows),refused=sum(r["result"]=="refused" for r in rows),
                           equivalent=equivalent)
    return summary

def accepted(summary):
    return bool(summary) and all(s["sampled"]>0 and s["refused"]+s["equivalent"]==s["sampled"]
                                 for s in summary.values())
