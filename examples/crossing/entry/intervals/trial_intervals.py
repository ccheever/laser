"""LLP 0049.017.013.012. Select, link and compare two Twist graphs on Darwin Arm64."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
frames = here.parent/"frames"
windows = here.parent/"windows"
sys.path.insert(0, str(frames))
from trial_frames import assembly, copies, costs, listing, obj, t

cases = [("twist",n) for n in [4096,0,257,1048576,1,2,3,4,5,7,8,15,16,17,23,24,31,32,33]]
costs.inputs["twist"] = ("rust pairs vector schedule shift safe", "expert old")
costs.series["interval-times.csv"] = cases
keys = {"exact":([1,"cases",1,"cases",1,"cases",1,1,16,16],58,182),
        "old":([1,1,4,"cases",0],73,74)}
controls = "rust pairs vector schedule shift safe expert".split()


def select(key,image=None):
    widths,ret,count = keys[key]
    code = t.out/"programs"/(key+".lsrm")
    dest = t.out/((image.name if image else "")+key)
    row = t.build(key,"twist",key+"_",{},[ret],windows/"twist.lsrk",code,dest,image,None,True,widths)
    t.require(len(row["words"])==count and row["alignment"]==64, key)
    if key == "exact":
        spans = [(p["lo"],p["hi_exclusive"]) for p in row["group_points"] if p["width"]=="cases"]
        t.require(spans==[(8,24),(4,8),(1,4)],spans)
        t.require((row["span_limit"],row["visit_limit"])==(24,1139),"declared limits")
    return row


def stage(image=None):
    with ThreadPoolExecutor(max_workers=2) as pool:
        rows = dict(zip(keys,pool.map(lambda k: select(k,image),keys)))
    for tag in ["source_blake3","ir_hash","witness_blake3"]:
        t.require(rows["exact"][tag]==rows["old"][tag],tag)
    return rows


def link(rows):
    opts = ["--cfg","window_trial","--cfg","interval_trial"]
    flags = ["-C","llvm-args=-align-all-functions=6",*opts]
    objects = [obj(frames/"rust.rs","rust",flags),copies(keys,t.out/"programs")]
    objects += [t.out/k/"lib.a" for k in keys]
    images,last = [],{}
    for i,order in enumerate([objects,objects[::-1]]):
        image = t.client(order,"interval"+str(i),
                         ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial",*opts])
        print(image.name,t.digest(image),flush=True)
        for key,row in stage(image).items():
            pc = int(row["linked"]["address"],16)
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key) and pc%64==0,key)
            last[key] = pc
            assembly(image,key,row["words"])
        for arm in controls:
            fn = arm+"_twist"
            body = listing(image,fn)
            label = re.search(r"^([0-9a-f]+) <_"+fn+r">:",body,re.M)
            t.require(label and int(label[1],16)%64==0,fn)
            text = re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s+(.+)$",body,re.M)
            while text and text[-1][1].startswith("nop"):
                text.pop()
            if arm=="expert":
                t.require([int(word,16) for word,_ in text]==rows["exact"]["words"],"expert mismatch")
                t.require(int(label[1],16)!=last["exact"],"merged symbols")
            t.require(last.get(fn)!=label[1],"unmoved "+fn)
            last[fn] = label[1]
            print(fn,label[1],len(text),"panic" in body,flush=True)
        print(t.run([image,windows/"twist.lsrk"]),flush=True)
        images.append(image)
    return images


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen)
    t.require(t.digest(windows/"expert.s") ==
              "2c6f34eb6ed90496b07eb334c8c3ff2314cfa683584cec848f27a9892c7e5de6",
              "the independent baseline changed")
    folder = t.out/"programs"
    folder.mkdir()
    (folder/"exact.lsrm").write_bytes((here/"exact.lsrm").read_bytes())
    (folder/"old.lsrm").write_bytes((windows/"twist.lsrm").read_bytes())
    rows = stage()
    images = link(rows)
    # An equivalent bit-field extract at PC 156 still changes the demanded word.
    alt = t.out/"equivalent.lsrm"
    alt.write_text((here/"exact.lsrm").read_text().replace("lsr w7,w6,#1","ubfx w7,w6,#1,#1"))
    other = t.build("exact","twist","exact_",{},[58],windows/"twist.lsrk",alt,t.out/"other",
                    None,None,True,keys["exact"][0])
    t.require(len(rows["exact"]["words"]) == len(other["words"]), "short interval")
    diff = [i for i,(a,b) in enumerate(zip(rows["exact"]["words"],other["words"])) if a!=b]
    t.require(diff == [156],diff)
    t.build("exact","twist","exact_",{},[58],windows/"twist.lsrk",alt,t.out/"different",
            images[0],"differs at word 156",True,keys["exact"][0])
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,360,cases)


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
    else:
        main()
