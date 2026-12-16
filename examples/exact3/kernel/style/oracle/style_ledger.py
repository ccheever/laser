"""Collect each assigned path once. Preserve group claims and normalize paths."""
import csv
from collections import Counter
from pathlib import Path
import re

def assigned(item):
    """Storage keeps its twelve rows at the root. Each other writer owns one ledger."""
    owner=Path(item["group"])
    with (owner/"coverage.csv").open() as ledger:
        records=list(csv.DictReader(ledger))
    if owner.name=="storage":
        assert not records,"storage claims must appear only at the root"
        with open("coverage.csv") as ledger:
            records=list(csv.DictReader(ledger))
    assert sorted(r["rust_path"] for r in records)==sorted(item["paths"].split(",")),owner
    return records


def rows():
    claims={}
    with open("GROUPS.tsv") as stream:
        for item in csv.DictReader(stream,delimiter="\t"):
            for r in assigned(item):
                name=r["rust_path"]
                assert name not in claims,name
                claims[name]=r
    assert len(claims)==80
    return [claims[p] for p in sorted(claims)]


def export_index(entries):
    """Keep manual usage notes, but derive ordering and counts from SEAMS.tsv."""
    text=Path("EXPORTS.md").read_text()
    marker="| Rust data | K declarations | Use | Lines waiting |\n|---|---|---|---:|\n"
    head,body=text.split(marker)
    table,tail=body.split("\n\n",1)
    records={}
    for path in ("shared/types.lsrk","shared/records.lsrk"):
        records[path]=set(re.findall(r"^pub record (\w+):",Path(path).read_text(),re.M))
    notes={}
    for row in table.splitlines():
        _,label,links,usage,_,_=row.split("|")
        name=label.strip(" `")
        assert name not in notes,name
        targets=re.findall(r"\[(\w+)\]\(([^)]+)\)",links)
        assert targets and all(t in records[p] for t,p in targets),(name,links)
        notes[name]=f"|{label}|{links}|{usage}|"
    rows=[]
    for name,kind,_,count,state in entries:
        if kind!="callback" and state in ("published","adopted"):
            rows.append(f"{notes.pop(name)} {int(count):,} |")
    assert not notes, f"review retired exports: {sorted(notes)}"
    return head+marker+"\n".join(rows)+"\n\n"+tail


def refresh_waiting(data):
    """Drop finished paths and update both views of the same provider requests."""
    partial={r["rust_path"]:int(r["rust_lines"]) for r in data if r["status"]=="partial"}
    finished={r["rust_path"] for r in data if r["status"] in ("complete","replayed")}
    with open("shared/consumers.tsv") as stream:
        for r in csv.DictReader(stream,delimiter="\t"):
            assert r["rust_path"].startswith("contract/")
            count=int(r["rust_lines"])
            known=partial.setdefault(r["rust_path"],count)
            assert known==count,r["rust_path"]

    with open("SEAMS.tsv") as stream:
        header,*entries=csv.reader(stream,delimiter="\t")
    providers={}
    for entry in entries:
        name,kind,paths,_,state=entry
        active=[p for p in paths.split(",") if p and p not in finished]
        assert active or state=="adopted", f"review final user of {name} before marking adopted"
        count=sum(partial[p] for p in active)
        entry[2:4]=[",".join(active),str(count)]
        if state=="open":
            assert name not in providers
            providers[name]=active,count
    entries.sort(key=lambda entry:-int(entry[3]))

    notes=Path("NEEDS.md")
    output=[]
    for line in notes.read_text().splitlines(keepends=True):
        if line.startswith("| ") and "`" in line:
            _,owner,typ,request,_,_,_=line.split("|")
            name=owner.split()[0].replace("-","_")+"::"+typ.strip(" `")
            paths,count=providers.pop(name)
            local=", ".join(f"`{Path(p).relative_to('kernel/style')}`" for p in paths)
            line=f"|{owner}|{typ}|{request}| {local} | {count:,} |\n"
        output.append(line)
    assert not providers, f"missing requests in NEEDS.md: {sorted(providers)}"
    exports=export_index(entries)
    with open("SEAMS.tsv","w") as dest:
        csv.writer(dest,delimiter="\t",lineterminator="\n").writerows([header,*entries])
    notes.write_text("".join(output))
    Path("EXPORTS.md").write_text(exports)


if __name__=='__main__':
    data=rows()
    refresh_waiting(data)
    with open('aggregate.csv','w') as dest:
        out=csv.DictWriter(dest,fieldnames=list(data[0]),lineterminator='\n')
        out.writeheader()
        out.writerows(data)
    totals=Counter()
    lines=Counter()
    for r in data:
        key=r['status'],r['rung']
        totals[key]+=1
        lines[key]+=int(r['rust_lines'])
    print(totals,lines,sum(lines.values()))
