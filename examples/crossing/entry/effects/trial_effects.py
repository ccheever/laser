"""Darwin Arm64. LLP 0049.017.013.010. Run once per layout."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
frames = here.parent/"frames"
sys.path.insert(0,str(frames))
from trial_frames import assembly, copies, costs, expand, listing, obj, select, t

lengths = {"flat":12, "flags":10, "address":10, "both":8}
arms = {f"{kind}{n}":(kind,n) for kind in lengths for n in (32,16)}
keys = [*arms, "setup", "mixed", "mark"]
cases = [("delta",n) for n in [4096,0,257,1048576,1,2,3,4,15,16,17,21,31,32,33]]
cases.append(("empty",0))
for workload in ("delta","empty"):
    costs.inputs[workload] = ("rust selective four eight sixteen matched",
        " ".join([k for k in arms if k!="both32"]+["setup","mixed","expert"]))
costs.series["effect-times.csv"] = cases


def program(key, controlled):
    if key in ("mixed","mark"):
        return (here/(key+".lsrm")).read_text()
    kind,n = arms.get(key,("both",32))
    folder = here.parent/"returns" if kind=="flat" else here
    text = (folder/(kind+".lsrm")).read_text().replace("cmp w1,#32",f"cmp w1,#{n}")
    # In the control layout, give all factorial arms the same setup
    # and wide loop PC. Swap the setup control to omit the spare moves.
    if kind in ("both","flags") and controlled != (key=="setup"):
        text = text.replace("x8,v0","x8,x9,v0")
        for op in ("b.hs vector","cbnz w1,one"):
            text = text.replace(op,"mov w9,#1\n\t\t"+op)
    if controlled:
        head,tail = text.split("\tone:\n")
        body,wide = tail.split("\tvector:\n")
        text = head.replace("b.hs vector","b.lo one")+"\tvector:\n"+wide+"\tone:\n"+body
    return text


def prepare(controlled):
    folder = t.out/"programs"
    folder.mkdir()
    for k in keys:
        (folder/(k+".lsrm")).write_text(program(k,controlled))


def stage(image=None):
    def check(key):
        name = "mark" if key=="mark" else "delta"
        src = here/"mark.lsrk" if key=="mark" else frames/"delta.lsrk"
        widths = {"mixed":[16,8,4,1,1], "mark":[1,16,4,4,1,1]}.get(key,[1,16,1])
        code = t.out/"programs"/(key+".lsrm")
        prefix = "laser_" if key=="mark" else key+"_"
        return select(key,image,name,widths,prefix,src,code)
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows = dict(zip(keys,pool.map(check,keys)))
    for key in keys[:-1]:
        for field in ["source_blake3","ir_hash","witness_blake3"]:
            t.require(rows[key][field]==rows["both32"][field],(key,field))
    return rows


def inspect(rows, controlled):
    wide = set()
    for key,(kind,_) in arms.items():
        row = rows[key]
        _,loop,one = (p["pc"] for p in row["group_points"])
        wide.add(loop)
        pc = one+lengths[kind]-1
        word = row["words"][pc]
        target = pc+(((word>>5 & 0x7ffff)^0x40000)-0x40000)
        op = 0x54000001 if kind in ("flags","both") else 0x35000001
        t.require(target==one and word & 0xff00001f == op, (key,word,target))
        print("linked",key,row["linked"]["address"],"wide",loop,"one",one,"length",pc-one+1)
    t.require(not controlled or len(wide)==1,wide)


def link(rows,controlled):
    flags = ["-C","llvm-args=-align-all-functions=6"]
    objects = [obj(frames/"rust.rs","rust",flags),obj(here/"rust.rs","expert",flags),
               copies(keys,t.out/"programs",expand)]
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i,order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial","--cfg","effect_trial"]
        image = t.client(order,"effects"+str(i),flags)
        print(image.name,t.digest(image))
        linked = stage(image)
        for key,row in linked.items():
            pc = row["linked"]["address"]
            t.require(row["words"]==rows[key]["words"] and pc!=last.get(key),key)
            last[key] = pc
            assembly(image,key,row["words"])
        inspect(linked,controlled)
        for arm in "iterator selective four eight sixteen matched expert".split():
            fn = arm+"_delta"
            body = listing(image,fn)
            address = re.search(r"^([0-9a-f]+) <_"+fn+r">:",body,re.M)
            t.require(address and int(address[1],16)%64==0 and "panic" not in body,fn)
            print("control",fn,address[1])
        print(t.run([image,frames/"delta.lsrk",here/"mark.lsrk"]),flush=True)
        images.append(image)
    return images


def main(controlled):
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen,"controlled",controlled)
    prepare(controlled)
    images = link(stage(),controlled)
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,120,cases)


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
    else:
        main("--controlled" in sys.argv)
