"""Darwin Arm64. See LLP 0049.017.013.009 for transfer and its limits."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
frames = here.parent/"frames"
sys.path.insert(0,str(frames))
from trial_frames import assembly, copies, costs, expand, listing, obj, select, source, t

keys = {
    "delta": ("delta",[16,8,4,1,1]),
    "direct": ("delta",[16,8,4,3,2,1]),
    "brief": ("delta",[16,4,1,1,0]),
    "assisted": ("delta",[16,8,4,1,1,0]),
    "flat": ("delta",[1,16,1]),
    "duo": ("lift",[2,1]),
    "undo": ("undo",[16,1,1]),
}
cases = []
for name in ["delta","brief","undo","empty","empty_undo","flat"]:
    sizes = [4096,0,257,1048576,1,2,3,4,16,21]
    if name.startswith("empty"):
        sizes = [0]
    if name in ("brief","flat"):
        sizes = sizes[:3]
    cases.extend((name,n) for n in sizes)
    costs.inputs[name] = (("rust four eight sixteen matched thirtytwo","") if name.endswith("undo")
                          else ("rust selective four eight sixteen matched","assisted direct"))
costs.series["return-times.csv"] = cases


def stage(image=None):
    def check(key):
        name, widths = keys[key]
        src = {"delta":frames/"delta.lsrk", "lift":source("lift"), "undo":here/"undo.lsrk"}[name]
        code = frames/"delta.lsrm" if key=="assisted" else here/(key+".lsrm")
        prefix = key+"_" if name=="delta" and key!="delta" else "laser_"
        return select(key,image,name,widths,prefix,src,code)
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows = dict(zip(keys,pool.map(check,keys)))
    for key in ["brief","direct","assisted","flat"]:
        for field in ["source_blake3","ir_hash","witness_blake3"]:
            t.require(rows[key][field]==rows["delta"][field],(key,field))
    return rows


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen)
    rows = stage()
    objects = [t.compile_control("fast"),obj(frames/"rust.rs","rust",["--cfg","return_trial"]),
               copies([k for k in keys if k!="assisted"],here,expand)]
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i, order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial","--cfg","return_trial"]
        image = t.client(order, "return"+str(i), flags)
        print(image.name,t.digest(image))
        for key,row in stage(image).items():
            pc = row["linked"]["address"]
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key),key)
            last[key] = pc
            if key!="assisted":
                assembly(image,key,row["words"])
        for kind in ["delta","undo"]:
            for arm in costs.methods(kind,cases)[0]:
                fn = ("iterator" if arm=="rust" else arm)+"_"+kind
                body = listing(image,fn)
                t.require("_"+fn+">:" in body and "panic" not in body,fn)
        print(t.run([image,source("lift"),frames/"delta.lsrk",here/"undo.lsrk"]),flush=True)
        images.append(image)
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,60,cases)


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1]!="--link-only":
        costs.report(Path(sys.argv[1]))
    else:
        main()
