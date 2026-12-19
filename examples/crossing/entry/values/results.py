"""Validate all complete crossover blocks and report paired cost ratios."""
import csv
from collections import Counter, defaultdict
from itertools import permutations
from statistics import median, quantiles
import sys


def require(ok, where):
    if not ok:
        raise ValueError(where)


def plans(name):
    if name == "ribbon":
        return {"k","same"}, ["rust","scalar"]
    if name == "lift":
        return {"k","same","mixed","matched","strict","bottom"}, ["rust","ordered","scalar","calls"]
    return {"k","same","branch","bottom","add","strict"}, ["rust","select","scalar","simple"]


def read(path):
    groups = defaultdict(dict)
    with open(path) as stream:
        for rec in csv.DictReader(stream):
            name, size = rec["workload"], int(rec["size"])
            key = (name, size, int(rec["placement"]))
            r = int(rec["round"])
            batch = int(rec["batch"])
            require(batch == (32768 if not size else max(1,262144//size)), key)
            arms, elapsed = rec["arm"].split(), rec["ns"].split()
            k, rust = plans(name)
            require(len(elapsed) == len(arms) == len(set(arms)) and set(arms) == k.union(rust), key)
            require(r not in groups[key] and all(int(x)>0 for x in elapsed), key)
            groups[key][r] = {arm:int(x)/batch for arm,x in zip(arms,elapsed)}
    expected = {(name,size,p) for p in [0,1] for name in ["lift","repair","ribbon","cluster","dense"]
                for size in ([4096] if name in ("dense","cluster") else [0,257,4096,1048576])}
    require(set(groups)==expected, "incomplete suite")
    n = len(next(iter(groups.values())))
    require(n and n%20 == 0, "incomplete block")
    for key,trials in sorted(groups.items()):
        require(set(trials) == set(range(1,n+1)), key)
        rows = [trials[r] for r in sorted(trials)]
        arms = rows[0].keys()
        width = len(arms)
        for i in range(0,n,width):
            block = rows[i:i+width]
            pos = Counter(pair for row in block for pair in enumerate(row))
            prior = Counter(pair for row in block for pair in zip(row,list(row)[1:]))
            require(len(pos)==width**2 and max(pos.values())==1, (key,i,"position"))
            require(prior==Counter(permutations(arms,2)), (key,i,"predecessor"))
        yield key, rows


def stats(rows,a,b):
    xs = [r[a]/r[b] for r in rows]
    n = len(rows[0])
    blocks = [median(xs[i:i+n]) for i in range(0,len(rows),n)]
    q1,mid,q3 = quantiles(xs,n=4,method="inclusive")
    return mid,q1,q3,min(blocks),max(blocks)


def report(key,rows):
    name,size,p = key
    candidates,rust = plans(name)
    def cost(tag):
        return median(r[tag] for r in rows)
    fastest = min(rust,key=cost)
    # Descriptive within-run comparison. Exclude the duplicate address.
    best = min(sorted(candidates-{"same"}),key=cost)
    scalar = min([t for t in rust if t in ("scalar","simple")], key=cost)
    _,lo,hi,_,_ = stats(rows,"k","same")
    floor = max(.02, abs(lo-1), abs(hi-1))
    print(name,size,p,len(rows),"ns/call", *(f"{t}={cost(t):.2f}" for t in sorted(rows[0])))
    print("  fastest Rust",fastest,"floor",round(floor,4))
    mid,q1,q3,_,_ = stats(rows,best,fastest)
    print(f"  best K {best}/{fastest} {mid:.3f} [{q1:.3f}, {q3:.3f}]")
    if name == "ribbon":
        for tag in ["rust","same"]:
            xs = [r["k"]/r[tag] for r in rows]
            wider = [median(xs[i:i+20]) for i in range(0,len(rows),20)]
            print("  20-round sensitivity k/"+tag,*(round(x,3) for x in wider))
    pairs = [("k",fastest),("k",scalar),("k","same")]
    if name != "ribbon":
        pairs.append(("k","strict"))
        if name=="lift":
            pairs += [("mixed","strict"),("matched","mixed"),("k","matched"),("k","bottom")]
        else:
            pairs += [("branch","strict"),("k","bottom"),("add","k"),("add",fastest),("add",scalar)]
    for a,b in dict.fromkeys(pairs):
        mid,q1,q3,low,high = stats(rows,a,b)
        win = high<1 and mid<1-floor
        print(f"  {a}/{b} {mid:.3f} [{q1:.3f}, {q3:.3f}] ({low:.3f}, {high:.3f})",
              "clears" if win and size==4096 and a=="k" and b=="strict" else "")


if __name__ == "__main__":
    for key, rows in read(sys.argv[1]):
        report(key,rows)
