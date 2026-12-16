"""One variant per edit. Share identical callees, clone each variant's callers."""
import json, re
import subprocess
from pathlib import Path


def check(laser, production, tests, edits):
    program=production+tests
    functions={m[1]:m[0] for m in re.finditer(
        r"^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*",program,re.M)}
    calls={name:set(re.findall(r"\b(\w+)\(",body)) for name,body in functions.items()}
    parts=[program]
    expected=set()
    for label,old,new,*limit in edits:
        targets=[name for name,f in functions.items() if old in f and (not limit or name==limit[0])]
        assert len(targets)==1 and functions[targets[0]].count(old)==1,(label,targets)
        changed=set(targets)
        while True:
            update={n for n,deps in calls.items() if deps & changed}
            if update<=changed:
                break
            changed.update(update)
        def rename(name):
            if name.startswith("test_gc_tree_"):
                return "test_gc_tree_mut_"+label+"__"+name[13:]
            return "gc_tree_mut_"+label+"__"+name
        assert any(n.startswith("test_gc_tree_") for n in changed),label
        expected.add(label)
        pattern=re.compile(r"\b("+"|".join(sorted(changed))+r")\(")
        for name,body in functions.items():
            if name in changed:
                parts.append(pattern.sub(lambda m:rename(m[1])+"(",(body.replace(old,new) if name==targets[0] else body)))
    Path("mutants.lsrk").write_text("\n".join(parts))
    from replay import laser_test
    code, report, failed=laser_test(laser, "mutants.lsrk", Path.cwd())
    killed={m[1] for m in map(re.compile(r"test_gc_tree_mut_(\w+?)__").match, failed) if m}
    if code!=1 or report["ok"] or expected!=killed:
        print(json.dumps(report)[-1200:])
        raise RuntimeError(f"unconfirmed mutations {sorted(expected-killed)}")
    # Every unmutated test passed in the same run.
    assert all(n.startswith("test_gc_tree_mut_") for n in failed), sorted(failed)
    print(f"{len(killed)} independent edits refused",flush=True)


def survivors(here):
    """Repeat each formerly accepted kmutate line in the ordinary test run."""
    import csv
    with (here.parent/"mutation-survivors.tsv").open() as stream:
        same={(r["file"], r["line"], r["was"], r["became"])
              for r in csv.DictReader(stream,delimiter="\t")}
    samples=[]
    for path in ["sample.tsv","sample3.tsv","sample4.tsv","sample5.tsv","sample6.tsv","sample7.tsv"]:
        with (here/path).open() as stream:
            samples.extend(csv.DictReader(stream,delimiter="\t"))
    # A sampled line that a later fix rewrote is restated, or retired with
    # the reason and the vectors that now refuse its faults.
    with (here/"restated.tsv").open() as stream:
        restated={r["source"]:r["now"] for r in csv.DictReader(stream,delimiter="\t")}
    equivalent=set()
    seen={}
    for i,row in enumerate(samples):
        if row["result"]!="SURVIVED":
            continue
        if row["source"] in restated:
            if not restated[row["source"]]:
                continue
            row=dict(row,source=restated[row["source"]])
        lines=(here.parent/row["file"]).read_text().splitlines()
        at=int(row["line"])-1
        # A later edit may move an unchanged sampled line.
        if lines[at].strip()!=row["source"]:
            at,=[j for j,line in enumerate(lines) if line.strip()==row["source"]]
        header=next(line for line in reversed(lines[:at]) if re.match(r"^(?:pub )?fn ",line))
        target=header.split("fn ")[1].split("(")[0]
        original=lines[at]
        assert original.strip()==row["source"]
        old=row["was"]
        new=row["became"].replace("(removed)","")
        assert old in original
        key=(row["file"],row["line"],old,new)
        if key in same:
            equivalent.add(key)
            continue
        # kmutate names the line, not the column. A word operator matches
        # whole words only, and the k-th row of one key on one line takes
        # the k-th occurrence, so repeated rows seed distinct faults.
        nth=seen.get(key,0)
        seen[key]=nth+1
        pattern=r"\b"+re.escape(old)+r"\b" if old.isalpha() else re.escape(old)
        spot=list(re.finditer(pattern,original))[nth]
        # Whole lines with their newline, so a line that prefixes another
        # (if r.at<roots: and if r.at<roots: r.op=6) still names one place,
        # and the lines before it until the text is unique in its function
        # (gc_tree_root has two lines "if dense:").
        start=lines.index(header)
        end=next((j for j in range(at+1,len(lines)) if re.match(r"^(?:@|(?:pub )?fn )",lines[j])),len(lines))
        body="\n".join(lines[start:end])+"\n"
        before=0
        while body.count("\n".join(lines[at-before:at+1])+"\n")>1:
            before+=1
        context="".join(line+"\n" for line in lines[at-before:at])
        mutated=original[:spot.start()]+new+original[spot.end():]
        yield ("sample"+str(i),context+original+"\n",context+mutated+"\n",target)
    assert same==equivalent, same-equivalent
