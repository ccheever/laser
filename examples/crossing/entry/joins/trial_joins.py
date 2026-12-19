"""Darwin Arm64 proof, linked replay, controls and measurements for LLP 0049.017.013.007."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/"groups"))
from trial_groups import assembly, copies, listing, obj, old, source, t
import costs
import seed_trial

keys = {
    "lift": ("lift",[8,1]),
    "middle": ("lift",[8,4,1]),
    "repair": ("repair",[8,1]),
    "ribbon": ("ribbon",[8,1]),
    "wide": ("lift",[10,12,8,1]),
    "alternate": ("lift",[2,3,1]),
}


def expand(text):
    # Only the literal repeated bodies used in Wide. Leave all label
    # resolution and independent encoding to LLVM.
    def repeat(m):
        return m[2].replace("\t\t\t","\t\t")*int(m[1])
    return re.sub(r"\t\tcomptime for k in 0\.\.<(\d+):\n((?:\t\t\t[^\n]*\n)+)",repeat,text)


def check(key,image=None):
    if key.startswith("seed_"):
        return seed_trial.check(key,image)
    name,widths = keys[key]
    code = here/(key+".lsrm")
    labels, instructions = {}, []
    for line in expand(code.read_text().split("\tentry:\n")[1]).splitlines():
        if line.endswith(":"):
            labels[line.strip()[:-1]] = len(instructions)
        elif line.strip():
            instructions.append(line.strip())
    returns = [i for i,op in enumerate(instructions) if op=="ret"]
    calls = {i: labels[op[3:]] for i,op in enumerate(instructions) if op.startswith("bl ")}
    dest = t.out/((image.name if image else "")+"join-"+key)
    prefix = "join_" if name==key else key+"_"
    row = t.build(key,name,prefix,calls,returns,source(name),code,dest,image,None,True,widths)
    heads = re.findall(r"^\tgroup (\w+) ",code.read_text(),re.M)
    t.require([labels[h] for h in heads]==[p["pc"] for p in row["group_points"]],key)
    t.require(len(row["words"])==len(instructions),key)
    return row


def stage(image=None):
    names = [*keys, "seed_lift", "seed_repair"]
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows = dict(zip(names,pool.map(lambda k: check(k,image),names)))
    for key,row in rows.items():
        for field in ["source_blake3","ir_hash","witness_blake3"]:
            t.require(row[field]==rows[row["function"].split(".")[-1]][field],(key,field))
    return rows

cases = []
for kind in ["lift","repair"]:
    for suffix in ["_chain","_free"]:
        workload = kind+suffix
        cases.extend((workload,n) for n in [0,4,257,4096])
        costs.inputs[workload] = (("rust scalar ordered tuned four","previous direct control")
                                 if kind=="lift" else ("rust scalar select simple tuned","previous"))
costs.series["join-times.csv"] = cases


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen)
    rows = stage()
    objects = [t.compile_control(tag) for tag in ["fast","scalar","ordered"]]
    objects += [old.compile_extra(n,s) for n in ["ribbon","select"] for s in [True,False]]
    objects += [obj(here.parent/"groups/tuned.rs","neon",["--cfg","join_trial"]),
                copies(keys,here,expand)]
    objects += [t.out/("join-"+k)/"lib.a" for k in keys]
    objects += [t.out/k/"lib.a" for k in ["seed_lift","seed_repair"]]
    images,last = [],{}
    for i,order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","join_trial"]
        image = t.client(order, "join"+str(i), flags)
        print(image.name,t.digest(image))
        seen = stage(image)
        for key,row in seen.items():
            pc = row["linked"]["address"]
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key), key)
            last[key]=pc
            if key in keys:
                assembly(image,key,row["words"])
        for fn in ["four_lift","fast_lift","ordered_lift","scalar_lift","tuned_lift",
                   "fast_repair","select_repair","simple_repair","scalar_repair","tuned_repair"]:
            body = listing(image,fn)
            t.require("_"+fn+">:" in body and "panic" not in body,fn)
        print(t.run([image,source("lift"),source("repair"),source("ribbon")]),flush=True)
        images.append(image)
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    costs.measure(t,images,60,cases)


if __name__=="__main__":
    if len(sys.argv)==2:
        costs.report(Path(sys.argv[1]))
    else:
        main()
