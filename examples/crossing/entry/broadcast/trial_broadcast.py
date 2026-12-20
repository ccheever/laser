"""LLP 0049.017.013.014. Darwin Arm64. Use --link-only to omit timing."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import struct
import sys

here = Path(__file__).resolve().parent
layout = here.parent/"layout"
sys.path.insert(0,str(layout))
from trial_layout import assembly, cases, compose, controls, copies, costs, obj, select, src, t

# The supplementary tree comparison has its own two images and data.
tree = "--tree" in sys.argv or any(Path(s).name=="tree-times.csv" for s in sys.argv[1:])
trial = "tree" if tree else "broadcast"
del costs.series["layout-times.csv"]
costs.series[trial+"-times.csv"] = cases
for name,_ in cases:
    extras = "expert" if tree else "expert scalar prior bridge wide parallel tree"
    costs.inputs[name] = ("safe tuned vector other matched",extras)

# key is also the symbol of the independently assembled copy.
keys = {"flowline":"flow_"}
arms = ["safe","tuned","vector","other","matched","expert","copy"]
if not tree:
    keys.update(bridge="bridge_",wide="wide_",prior="prior_",parallel="parallel_",tree="tree_")
    arms.insert(-1,"scalar")


def prepare():
    for name,expected in [
        ("flowline.lsrm","d09d044ae1c89066a110891864a0bdb4ed578f23b1541dde486f8524606d2098"),
        ("controls.rs","d2c9d08993c7bc6c9473987f1b7c25035a0c090053d612bd9ed8c5ccd23bea9e"),
        ("expert.s","9c120e405504da53015533830558839fce20897c99ebf27edfda2b73de0a7613")]:
        t.require(t.digest(layout/name)==expected, "changed "+name)
    (t.out/"controls.rs").write_text((layout/"controls.rs").read_text()+"\n"+
                                     (here/"matched.rs").read_text())
    if tree:
        (t.out/"flowline.lsrm").write_bytes((here/"tree.lsrm").read_bytes())
        return
    code = (here/"lanes.lsrm").read_text()
    (t.out/"flowline.lsrm").write_text(code)
    (t.out/"prior.lsrm").write_bytes((layout/"flowline.lsrm").read_bytes())
    for variant in ["wide","parallel","tree"]:
        codefile = variant+".lsrm"
        (t.out/codefile).write_bytes((here/codefile).read_bytes())
    # Only the two cross-lane moves differ. Both variants carry v0.
    bridge,n = re.subn(r"dup (v[56]\.4s),(v[34]\.s\[3\])",r"umov w6,\2\n\t\tdup \1,w6",code)
    t.require(n==2,"unexpected broadcast sites")
    (t.out/"bridge.lsrm").write_text(bridge)
    # Preserve the independent short schedule, which separately sums
    # the original origin and needs w4 live through its return.
    short,long = (layout/"expert.s").read_text().split("LFloLarge:")
    before = "    mla     v29.4s, v31.4s, v1.s[3]"
    after = "    umov w15, v1.s[3]\n    add w4, w4, w15\n    dup v29.4s, w4"
    t.require(long.count(before)==4 and not re.search(r"\b[wx]15\b",long),"carry sites")
    (t.out/"scalar.s").write_text(short+"LFloLarge:"+long.replace(before,after))
    (t.out/"scalar.rs").write_text((layout/"expert.rs").read_text()
        .replace("expert_flowline","scalar_flowline").replace("expert.s","scalar.s"))


def stage(image=None):
    def build(k):
        return select(image,None,t.out/(k+".lsrm"),keys[k],k)
    with ThreadPoolExecutor(max_workers=2) as pool:
        rows = dict(zip(keys,pool.map(build,keys)))
    for name in ("source_blake3","ir_hash","witness_blake3","interface_blake3"):
        t.require(len({r[name] for r in rows.values()})==1,name)
    t.require(rows["flowline"]["source_blake3"]==
              "00406e0ba7150ed2cdd1a124006ea58ac80988338134810e2bc3caef6915bd1a","portable source")
    return rows


def check_expansion(direct, bridge):
    # Only B.cond and CBZ occur here. Translate their signed word
    # displacements through the two instruction insertions.
    expansions = {0x4e1c0465:(0x0e1c3c66,0x4e040cc5),0x4e1c0486:(0x0e1c3c86,0x4e040cc6)}
    sites = [i for i,w in enumerate(direct) if w in expansions]
    t.require([direct[i] for i in sites]==list(expansions),"two broadcast sites")
    def new_pc(i):
        t.require(0<=i<len(direct),i)
        return i+sum(j<i for j in sites)
    expected = []
    for pc,w in enumerate(direct):
        if w in expansions:
            expected.extend(expansions[w])
            continue
        if w & 0xff000010 == 0x54000000 or w & 0xff000000 == 0x34000000:
            old = (((w>>5)&0x7ffff)^0x40000)-0x40000
            rel = new_pc(pc+old)-new_pc(pc)
            w = (w & ~(0x7ffff<<5)) | ((rel&0x7ffff)<<5)
        expected.append(w)
    t.require(expected==bridge,"unmatched bridge instructions")
    print("exact expansion",sites,flush=True)


def link(rows):
    flags = ["-C","llvm-args=-align-all-functions=6","--crate-type","lib"]
    if tree:
        flags += ["--cfg","tree_trial"]
    objects = [obj(t.out/"controls.rs","controls",flags),obj(layout/"expert.rs","expert")]
    if not tree:
        objects.append(obj(t.out/"scalar.rs","scalar"))
    objects.append(copies(keys,t.out))
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i,order in enumerate([objects,objects[::-1]]):
        image = t.client(order,trial+str(i),
                         ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial",
                          "--cfg","layout_trial","--cfg",trial+"_trial"])
        print(image.name,t.digest(image),flush=True)
        seen = stage(image)
        addresses = {}
        for k,row in seen.items():
            t.require(row["words"]==rows[k]["words"],k)
            assembly(image,k,row["words"])
            addresses[k] = int(row["linked"]["address"],16)
        if not tree:
            check_expansion(seen["flowline"]["words"],seen["bridge"]["words"])
        controls(image,addresses,arms)
        for arm in arms:
            text = (t.out/(image.name+"."+arm+"_flowline.txt")).read_text()
            t.require(not re.search(r"\bsp\b|\bbl\b|panic",text), "expected leaf "+arm)
        t.require(len(set(addresses.values()))==len(addresses),"merged symbols")
        for k,pc in addresses.items():
            t.require(last.get(k)!=pc,"unmoved "+k)
        last.update(addresses)
        if i==0:
            row = seen["flowline"]
            # Demand a different source lane in the file. Never execute it.
            pc = row["words"].index(0x4e1c0465)
            bad = t.out/"wronglane"
            data = bytearray(image.read_bytes())
            struct.pack_into("<I",data,row["linked"]["file_offset"]+4*pc,row["words"][pc]^(1<<19))
            bad.write_bytes(data)
            select(bad,f"differs at word {pc}",t.out/"flowline.lsrm",keys["flowline"])
            print("refused changed lane",pc,flush=True)
        print(t.run([image,src]),flush=True)
        images.append(image)
    return images


def comparisons(path):
    if tree:
        return  # costs.report already includes k/matched for every workload.
    data = costs.read(path,False,cases)
    cal = costs.read(path.with_name("broadcast-calibration.csv"),True,cases)
    wins = []
    for name,n in cases:
        for i in range(2):
            rows = data[i,name,n]
            best = costs.best(cal[i,name,n],costs.inputs[name][0].split())
            floor = max(.02,costs.spread(rows,"k","same"),costs.spread(rows,best,"repeat"))
            for a,b in [("k","bridge"),("wide","prior"),("expert","scalar"),
                        ("tree","wide"),("parallel","k"),("tree","expert"),("tree","matched"),
                        ("tree",best),("k","matched"),("k",best)]:
                win,text = costs.estimate(rows,a,b,floor)
                print("paired",name,n,i,text)
                if (name,n,a,b)==("dense",4096,"k","bridge"):
                    wins.append(win)
    print("lane broadcast at 4096", "win" if wins==[True,True] else "open")


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen,flush=True)
    prepare()
    rows = stage()
    images = link(rows)
    for k in keys:
        compose(t.out/k/"selection.lean","flowline")
        (t.out/"flowlinePages.lean").rename(t.out/k/"pages.lean")
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,180 if tree else 480,cases)
        comparisons(t.out/(trial+"-times.csv"))


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
        comparisons(Path(sys.argv[1]))
    else:
        main()
