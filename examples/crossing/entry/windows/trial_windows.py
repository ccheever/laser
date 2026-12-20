"""Darwin Arm64. LLP 0049.017.013.011. One body for several sizes."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
frames = here.parent/"frames"
effects = here.parent/"effects"
sys.path.insert(0, str(frames))
from trial_frames import assembly, copies, costs, expand, listing, obj, select, t

keys = {"window":[1,1,4,"cases"], "expanded":[1,1,4,1,4,5,6,7],
        "carried":[1,1,16,4,"cases"], "previous":[1,16,1], "twist":[1,1,4,"cases",0]}
cases = [("delta",n) for n in [4096,0,257,1048576,1,2,3,4,5,6,7,8,9,15,16,17,20,21,31,32,33]]
cases.append(("empty",0))
cases.extend(("twist",n) for n in [4096,0,257,1048576,2,3,4,5])
costs.inputs["twist"] = ("rust pairs vector", "expert")
for workload in ("delta","empty"):
    costs.inputs[workload] = ("rust selective four eight sixteen matched overlap front deferred parallel",
                              "previous carried expanded expert")
costs.series["window-times.csv"] = cases


def stage(image=None):
    def check(key):
        name = "twist" if key == "twist" else "delta"
        src = here/"twist.lsrk" if key == "twist" else frames/"delta.lsrk"
        code = t.out/"programs"/(key+".lsrm")
        row = select(key,image,name,keys[key],key+"_",src,code)
        spans = [(p["lo"],p["hi_exclusive"]) for p in row["group_points"] if p["width"]=="cases"]
        want = [(2,5)] if key == "twist" else [(4,8)]
        t.require(spans == (want if "cases" in keys[key] else []), key)
        return row
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows = dict(zip(keys,pool.map(check,keys)))
    for key in keys:
        if key != "twist":
            for field in ["source_blake3","ir_hash","witness_blake3"]:
                t.require(rows[key][field]==rows["window"][field],(key,field))
    return rows


def link(rows):
    flags = ["-C","llvm-args=-align-all-functions=6"]
    objects = [obj(frames/"rust.rs","rust",flags+["--cfg","window_trial"]),
               obj(effects/"rust.rs","expert",flags),copies(keys,t.out/"programs",expand)]
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i,order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial","--cfg","window_trial"]
        image = t.client(order,"windows"+str(i),flags)
        print(image.name,t.digest(image))
        for key,row in stage(image).items():
            pc = row["linked"]["address"]
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key),key)
            last[key] = pc
            assembly(image,key,row["words"])
            print("linked",key,pc,len(row["words"]))
        for arm in "iterator selective four eight sixteen matched overlap front deferred parallel expert".split():
            fn = arm+"_delta"
            body = listing(image,fn)
            address = re.search(r"^([0-9a-f]+) <_"+fn+r">:",body,re.M)
            t.require(address and int(address[1],16)%64==0 and "panic" not in body,fn)
            print("control",fn,address[1])
        for fn in ["rust_twist","pairs_twist","vector_twist","expert_twist"]:
            body = listing(image,fn)
            address = re.search(r"^([0-9a-f]+) <_"+fn+r">:",body,re.M)
            t.require(address and int(address[1],16)%64==0 and "panic" not in body,fn)
            print("control",fn,address[1])
        print(t.run([image,frames/"delta.lsrk",here/"twist.lsrk"]),flush=True)
        images.append(image)
    return images


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen)
    folder = t.out/"programs"
    folder.mkdir()
    for k in keys:
        source = effects/"both.lsrm" if k=="previous" else here/(k+".lsrm")
        (folder/(k+".lsrm")).write_bytes(source.read_bytes())
    images = link(stage())
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,360,cases)


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
    else:
        main()
