"""Darwin Arm64 Flowline. LLP 0049.017.013.013."""
from pathlib import Path
import re
import struct
import sys
from time import monotonic

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent/"frames"))
from trial_frames import assembly, copies, costs, expand, listing, obj, t

cases = []
for name in ["dense","sparse","pages","short","left","right","both"]:
    sizes = [0,257,4096,1048576]
    if name=="dense":
        sizes[1:1] = [1,4,8,16,17,33]
    if name in ("left","right","both"):
        sizes = [257]
    cases.extend((name,n) for n in sizes)
    costs.inputs[name] = ("safe tuned vector other","expert encore")
costs.series["layout-times.csv"] = cases
src = here/"flowline.lsrk"


def select(image=None, refuse=None, code=here/"flowline.lsrm", prefix="flow_", dest_name="selected"):
    text = code.read_text()
    labels, ops = {}, []
    for line in expand(text.split("\tentry:\n")[1]).splitlines():
        if line.endswith(":"):
            labels[line.strip()[:-1]] = len(ops)
        elif line.strip() and not line.strip().startswith("//"):
            ops.append(line.strip())
    groups = re.findall(r"^\tgroup (\w+) (\d+|cases) ",text,re.M)
    widths = [int(w) if w!="cases" else w for _,w in groups]
    calls = {i: labels[op[3:]] for i,op in enumerate(ops) if op.startswith("bl ")}
    ret = [i for i,op in enumerate(ops) if op=="ret"]
    dest = t.out/((image.name if image else "")+dest_name)
    row = t.build("flowline","flowline",prefix,calls,ret,src,code,dest,image,refuse,True,widths)
    if not refuse:
        t.require(len(row["words"])==len(ops) and row["alignment"]==64, "size or alignment")
        t.require([labels[k] for k,_ in groups]==[p["pc"] for p in row["group_points"]],"groups")
    return row


def controls(image, addresses, arms):
    for arm in arms:
        fn = arm+"_flowline"
        body = listing(image,fn)
        label = re.search(r"^([0-9a-f]+) <_"+fn+r">:",body,re.M)
        t.require(label and int(label[1],16)%64==0,fn)
        text = re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s+(.+)$",body,re.M)
        while text and (text[-1][1].startswith("nop") or text[-1][0]=="00000000"):
            text.pop()
        t.require(text,fn)
        print(fn,label[1],len(text),"panic" in body,flush=True)
        addresses[arm] = int(label[1],16)


def compare(image, selected, last):
    row = select(image)
    t.require(row["words"]==selected["words"], "changed selection")
    assembly(image,"flowline",row["words"])
    addresses = {"selected":int(row["linked"]["address"],16)}
    controls(image,addresses,["safe","tuned","vector","other","expert","copy"])
    t.require(len(set(addresses.values()))==len(addresses),"merged symbols")
    for key,pc in addresses.items():
        t.require(last.get(key)!=pc,"unmoved "+key)
    last.update(addresses)
    print(t.run([image,src]),flush=True)
    return row


def link(row):
    flags = ["-C","llvm-args=-align-all-functions=6","--crate-type","lib"]
    objects = [obj(here/"controls.rs","controls",flags),obj(here/"expert.rs","expert"),
               copies(["flowline"],here,expand),t.out/"selected/lib.a"]
    images, last = [], {}
    for i,order in enumerate([objects,objects[::-1]]):
        image = t.client(order,"layout"+str(i),
                         ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial","--cfg","layout_trial"])
        print(image.name,t.digest(image),flush=True)
        selected = compare(image,row,last)
        if i==0:
            bad = t.out/"changed"
            data = bytearray(image.read_bytes())
            pc = len(row["words"])//2
            struct.pack_into("<I",data,selected["linked"]["file_offset"]+4*pc,row["words"][pc]^1)
            bad.write_bytes(data)
            select(bad,f"differs at word {pc}")
            print("changed body refused at",pc,flush=True)
        images.append(image)
    return images


def compose(proof, name):
    start = monotonic()
    target = t.out/(name+"Pages.lean")
    files = [proof,here/"Serial.lean",here/"Slicing.lean",here/(name+".rule.lean.in"),
             here/"Connect.lean.in",here/"Witness.lean.in"]
    target.write_text("\n".join(p.read_text() for p in files))
    report = t.run(["lean","-j2","-DwarningAsError=true",target])
    suffix = " depends on axioms: [propext, Classical.choice, Quot.sound]"
    t.require(report.strip().splitlines()==[
        "'Laser.Entry."+thm+"'"+suffix for thm in ("projection","equivalent","pages","splitPage","inhabited")
    ], report[:350])
    print(name,"composed",t.digest(target),round(monotonic()-start,3),flush=True)


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen,flush=True)
    row = select()
    images = link(row)
    compose(t.out/"selected/selection.lean","flowline")
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,360,cases)


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
    elif len(sys.argv)==3 and sys.argv[1]=="--twist":
        compose(Path(sys.argv[2]),"twist")
    else:
        main()
