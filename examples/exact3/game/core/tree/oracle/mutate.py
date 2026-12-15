"""One variant per edit. Share identical callees, clone each variant's callers."""
import re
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
    trial=subprocess.run([laser,"test","mutants.lsrk","--target=native64"],
        text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    Path("mutations.log").write_text(trial.stdout)
    killed=set(re.findall(r"FAIL test_gc_tree_mut_(\w+?)__",trial.stdout))
    if not trial.returncode or expected!=killed or "3-arm parity" not in trial.stdout:
        print(trial.stdout[-1200:])
        raise RuntimeError(f"unconfirmed mutations {sorted(expected-killed)}")
    assert not re.search(r"FAIL test_gc_tree_(?!mut_)",trial.stdout)
    print(f"{len(killed)} independent edits refused",flush=True)


def survivors(here):
    """Repeat each formerly accepted kmutate line in the ordinary test run."""
    import csv
    with (here.parent/"mutation-survivors.tsv").open() as stream:
        same={(r["file"], r["line"], r["was"], r["became"])
              for r in csv.DictReader(stream,delimiter="\t")}
    samples=[]
    for path in ["sample.tsv","sample3.tsv"]:
        with (here/path).open() as stream:
            samples.extend(csv.DictReader(stream,delimiter="\t"))
    # A sampled line that a later fix rewrote is restated, or retired with
    # the reason and the vectors that now refuse its faults.
    with (here/"restated.tsv").open() as stream:
        restated={r["source"]:r["now"] for r in csv.DictReader(stream,delimiter="\t")}
    equivalent=set()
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
        yield ("sample"+str(i),original,original.replace(old,new,1),target)
    assert same==equivalent, same-equivalent
