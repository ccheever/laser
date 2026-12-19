"""LLP 0049.017.013.005. Use the same host, linking and byte checks as strict."""
from pathlib import Path
import argparse
import hashlib
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent/"visit"))
import trial as t

plans = {
    "lift": ("lift", "laser_", {}, [16]),
    "matched": ("lift", "matched_", {}, [16]),
    "mixed": ("lift", "mixed_", {9: 20}, [19, 21]),
    "select": ("repair", "laser_", {}, [18]),
    "contribution": ("repair", "add_", {}, [18]),
    "branch": ("repair", "branch_", {}, [16]),
    "bottom": ("repair", "bottom_", {}, [16]),
    "ribbon": ("ribbon", "laser_", {}, [18]),
}
strict = ["lift", "bottom_lift", "repair"]


def source(name):
    return (here if name == "ribbon" else t.here)/(name+".lsrk")


def choose(key, image=None, refuse=None, alternate=None):
    folder = t.out/((image.name if image else "") + "values-" + key)
    name, prefix, calls, returns = plans[key]
    return t.build(key, name, alternate or prefix, calls, returns, source(name),
                   here/(key+".lsrm"), t.out/"refused" if refuse else folder,
                   image, refuse, values=True)


def compile_extra(name, scalar):
    path = t.out/(name+("-scalar" if scalar else "")+".o")
    flags = ["--cfg","scalar","-C","no-vectorize-loops","-C","no-vectorize-slp"] if scalar else []
    t.run(t.rust+flags+["--emit=obj",here/(name+".rs"),"-o",path])
    return path


def inspect(image):
    for fn in ["calls_lift","fast_lift","ordered_lift","scalar_lift","fast_repair",
               "scalar_repair","select_repair","simple_repair","fast_ribbon","scalar_ribbon"]:
        listing = t.run(["llvm-objdump","-d","--no-show-raw-insn","--disassemble-symbols=_"+fn,image])
        (t.out/(image.name+"."+fn+".txt")).write_text(listing)
        ins = re.findall(r"^[0-9a-f]+:\s+(.+)$", listing, re.M)
        while ins and ins[-1].startswith("nop"):
            ins.pop()
        t.require(ins and "panic" not in listing, fn)
        calls = re.findall(r"\bbl\s+\S+ <_(\w+)>",listing)
        expected = ["difference","combine","difference"] if fn == "calls_lift" else []
        t.require(calls == expected and len(calls) == sum(i.startswith("bl\t") for i in ins), fn)
        simd = bool(re.search(r"\b[vq]\d+",listing))
        print(fn,4*len(ins),"stack",next((i for i in ins if "sp," in i),"-"),"vector",simd)
        if fn.startswith(("scalar_", "simple_")):
            t.require(not simd, fn)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rounds",type=int,default=60)
    opts = ap.parse_args()
    t.require(opts.rounds >= 0 and opts.rounds % 20 == 0, "incomplete blocks")
    print(t.run(["rustc","-Vv"]), t.run(["sysctl","-n","machdep.cpu.brand_string"]))
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3", frozen, "SHA-256", hashlib.sha256(t.compiler.read_bytes()).hexdigest())
    built = {k:choose(k) for k in plans}
    old = {k:t.select(k,t.out/k) for k in strict}
    for k, (name, *_) in plans.items():
        if name in old:
            for field in ["source_blake3", "ir_hash", "witness_blake3"]:
                t.require(built[k][field] == old[name][field], (k,field))
    objects = [t.compile_control(tag) for tag in ["calls","fast","scalar","ordered"]]
    objects += [compile_extra(n,s) for n in ["ribbon","select"] for s in [True,False]]
    objects += [t.out/k/"lib.a" for k in strict]
    objects += [t.out/("values-"+k)/"lib.a" for k in plans]
    images, previous = [], {}
    for i, order in enumerate([objects,objects[::-1]]):
        image = t.client(order,"client"+str(i),["--cfg","value_trial"])
        images.append(image)
        print(image.name,"BLAKE3",t.digest(image))
        inspect(image)
        for k in plans:
            row = choose(k,image)
            t.require(row["words"] == built[k]["words"], k)
            addr = row["linked"]["address"]
            t.require(addr != previous.get(k), "same layout "+k)
            previous[k] = addr
        for k in strict:
            row = t.select(k,t.out/(image.name+k),image)
            t.require(row["words"] == old[k]["words"], k)
            addr = row["linked"]["address"]
            t.require(addr != previous.get("strict-"+k), "same strict layout "+k)
            previous["strict-"+k] = addr
        # A proven implementation of the identical K source and contract,
        # under the requested name, still has to be the requested schedule.
        choose("matched",image,"differs at word 3","laser_")
        # An existing strict symbol alone cannot satisfy a value demand.
        choose("lift",image,"expected one Darwin Arm64 executable entry","bottom_")
        print(t.run([image,source("lift"),source("repair"),source("ribbon")]),flush=True)
    t.require(t.digest(t.compiler) == frozen, "compiler changed")
    if opts.rounds:
        with (t.out/"times.csv").open("w") as f:
            f.write("placement,round,workload,size,arm,batch,ns\n")
            for i,image in enumerate(images):
                f.writelines(t.paired(t.run([image,"time",str(opts.rounds),str(i)])))
    print("checked",t.out)


if __name__ == "__main__":
    main()
