"""Darwin Arm64. See LLP 0049.017.013.008 for the experiment and limits."""
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent/"joins"))
from trial_joins import assembly, copies, costs, expand, listing, obj, source, t

keys = {"supply": ("lift", [10,12,2,10,12,11,13,13,14,8,1]),
        "delta": ("delta", [16,8,4,1,1,0]), "short": ("delta", [8,1,1,0])}
cases = []
for name in ["still", "sparse", "half", "cluster", "dense"]:
    cases.extend((name,n) for n in [0,257,4096])
    costs.inputs[name] = ("rust selective four eight sixteen matched", "short twin")
cases.append(("half",1048576))
cases.extend(("half",n) for n in range(1,22))
costs.series["frame-times.csv"] = cases


def trace(ops, labels, heads, weights=None):
    # Count each declared body once per checked size, charging
    # both arms, shared suffixes on each path and every BL.
    coverage, reached, peak, count = set(), set(), 0, 0
    for start in [0,*heads]:
        pending, words = [(start,False)], set()
        while pending:
            pc, miss = pending.pop()
            op = ops[pc]
            words.add(pc)
            coverage.add(pc)
            count += (weights or {}).get(start, 1)
            t.require(count <= 1024, (start,pc))
            def add(dst, bad=False):
                if dst in heads and not (miss or bad):
                    reached.add(dst)
                else:
                    pending.append((dst,miss or bad))
            if op == "ret":
                continue
            if op.startswith(("b ", "bl ", "b.hs ", "b.lo ", "b.eq ", "b.ne ", "cbnz ", "cbz ")):
                dst = labels[re.split("[ ,]",op)[-1]]
                add(dst, ops[pc-1] == "cmp w3,w1")
            if not op.startswith("b "):
                add(pc+1)
        peak = max(peak,len(words))
    t.require(coverage == set(range(len(ops))) and reached == set(heads),reached)
    t.require(peak <= 256,peak)
    return count, peak


def check(key, image=None):
    name, widths = keys[key]
    code = here/(key+".lsrm")
    src = source(name) if key == "supply" else here/"delta.lsrk"
    prefix = "short_" if key == "short" else "laser_"
    return select(key,image,name,widths,prefix,src,code)


def select(key,image,name,widths,prefix,src,code):
    labels, ops = {}, []
    text = code.read_text()
    for line in expand(text.split("\tentry:\n")[1]).splitlines():
        if line.endswith(":"):
            labels[line.strip()[:-1]] = len(ops)
        elif line.strip():
            ops.append(line.strip())
    returns = [i for i,op in enumerate(ops) if op=="ret"]
    calls = {i: labels[op[3:]] for i,op in enumerate(ops) if op.startswith("bl ")}
    heads = [labels[h] for h in re.findall(r"^\tgroup (\w+) ",text,re.M)]
    extents = re.findall(r"^\tgroup (\w+) cases remaining w\d+ in (\d+)\.\.<(\d+) ",text,re.M)
    weights = {labels[h]: int(hi)-int(lo) for h,lo,hi in extents}
    spent, peak = trace(ops,labels,heads,weights)
    print(f"{key} visits {spent} peak {peak}",flush=True)
    if key == "supply":
        t.require((len(ops),spent,len(calls)) == (998,1024,12), key)
    dest = t.out/((image.name if image else "")+key)
    row = t.build(key,name,prefix,calls,returns,src,code,dest,image,None,True,widths)
    t.require(heads == [p["pc"] for p in row["group_points"]],key)
    t.require(len(row["words"])==len(ops),key)
    return row


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3", frozen)
    rows = {k:check(k) for k in keys}
    for field in ["source_blake3","ir_hash","witness_blake3"]:
        t.require(rows["short"][field]==rows["delta"][field],field)
    objects = [t.compile_control("fast"),obj(here/"rust.rs","rust"),copies(keys,here,expand)]
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i, order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial"]
        image = t.client(order, "frame"+str(i), flags)
        print(image.name,t.digest(image))
        for key in keys:
            row = check(key,image)
            pc = row["linked"]["address"]
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key), key)
            last[key] = pc
            assembly(image,key,row["words"])
        for arm in "iterator selective four eight sixteen matched".split():
            fn = arm+"_delta"
            body = listing(image,fn)
            t.require("_"+fn+">:" in body and "panic" not in body,fn)
        print(t.run([image,source("lift"),here/"delta.lsrk"]),flush=True)
        images.append(image)
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    costs.measure(t,images,60,cases)


if __name__ == "__main__":
    if len(sys.argv)==2:
        costs.report(Path(sys.argv[1]))
    else:
        main()
