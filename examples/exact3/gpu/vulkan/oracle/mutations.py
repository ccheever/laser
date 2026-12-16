"""Rebuild each seeded change in isolation. Never count a timeout as a refusal."""
import csv
import json
import os
from pathlib import Path
import shlex
import subprocess

# Each targeted fault must compile and fail an assertion.
FAULTS = [
    ("convert", "drop presentation copy", "flags=flags|5", "flags=flags|4"),
    ("convert", "buffer indirect", "flags=flags|256", "flags=flags|128"),
    ("convert", "format table", r"\x25\x2b", r"\x26\x2b"),
    ("timing", "ignore zero actual time", "if at==0: return gv_core_one", "if at==1: return gv_core_one"),
    ("timing", "unbounded timing queue", "if n==10:", "if n==11:"),
    ("timing", "expiry equality", "at>=q[p+2]", "at>q[p+2]"),
    ("slots", "miss fourth word", "row.d==item.d", "row.d==row.d"),
    ("slots", "map lower bound", "row.key<key", "row.key<=key"),
    ("profile", "allow missing robustness", "if (f&1)==0: return 15", "if (f&1)==0: return 0"),
    ("profile", "promotion boundary", "api>=GV_API13", "api>GV_API13"),
    ("profile", "omit probe", "tag: 12", "tag: 13"),
    ("profile", "display timing list", "paced!=0 and p[10]", "paced==0 and p[10]"),
    ("profile", "clamp ceiling", "bits>=0x41800000: return 16", "bits>=0x41800000: return 15"),
    ("profile", "capability bit", "p[24]!=0: caps=caps|8", "p[24]!=0: caps=caps|4"),
    ("profile", "refusal text", "lower requirements", "lower requirement"),
]

def targeted(s, commands):
    refused = {}
    for group, name, old, new in FAULTS:
        src = Path("core", group+".lsrk").read_text()
        assert src.count(old)==1, name
        (s/"fault.lsrk").write_text((s/(group+".prefix")).read_text()+src.replace(old,new)
                                    +(s/(group+".tests")).read_text())
        p = subprocess.run([os.environ["LASER"],"test",s/"fault.lsrk","--json"],
                           capture_output=True,text=True)
        commands.append(dict(command="$LASER test $S/fault.lsrk --json",mutation=name,exit=p.returncode))
        if not p.stdout.startswith("{"):
            raise RuntimeError((name,p.stdout,p.stderr))
        stats = json.loads(p.stdout)
        import laser_report
        assert p.returncode == 1
        laser_report.check(stats,s/"fault.lsrk",fault=True)
        refused[name] = stats["failed"]
    return refused

def campaigns(s, commands):
    with Path("mutation-survivors.tsv").open() as f:
        equivalent = {(r["file"],r["line"],r["was"],r["became"])
                      for r in csv.DictReader(f,delimiter="\t") if r["reason"].strip()}
    counts = {}
    for name in Path("core/join.txt").read_text().splitlines():
        group = Path(name).stem
        from sweeps import previous
        saved=previous("core",group)
        if saved:
            counts[group]=saved
            continue
        root = "core/"+name
        out = s/(group+".tsv")
        out.unlink(missing_ok=True)
        command = ('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                   f'cat "$S/{group}.prefix" {name} "$S/{group}.tests" > mutated.lsrk '
                   '&& "$LASER" test mutated.lsrk --json')
        args = ["kmutate",root,"--root","core","--jobs","2","--max","40","--seed","1",
                "--timeout","60","--run",command,"--out",str(out)]
        p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (s/(group+".log")).write_text(p.stdout)
        print(p.stdout.strip(),flush=True)
        commands.append(dict(command=shlex.join(args).replace(str(s),"$S"),exit=p.returncode))
        with out.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows)==40 and all(r["file"]==name for r in rows)
        survived = 0
        for r in rows:
            if r["result"]=="refused":
                continue
            assert r["result"]=="SURVIVED" and (root,r["line"],r["was"],r["became"]) in equivalent, r
            survived += 1
        assert p.returncode in ([0,1] if survived else [0])
        counts[group] = dict(seeded=len(rows),refused=len(rows)-survived,equivalent=survived,timed_out=0)
    return counts
