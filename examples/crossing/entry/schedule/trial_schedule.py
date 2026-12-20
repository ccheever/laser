"""LLP 0049.017.013.015. One checked loop and a complete inspection."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
layout = here.parent/"layout"
sys.path.insert(0, str(layout))
from trial_layout import assembly, cases, compose, controls, copies, costs, obj, select, src, t

del costs.series["layout-times.csv"]
costs.series["schedule-times.csv"] = cases
for name,_ in cases:
    costs.inputs[name] = ("safe tuned vector other matched","expert prior direct ordinary straight")

keys = {"flowline":"flow_", "direct":"direct_", "prior":"prior_"}
arms = ["safe","tuned","vector","other","matched","expert","ordinary","straight","copy"]


def prepare():
    for name,expected in [
        ("flowline.lsrm","d09d044ae1c89066a110891864a0bdb4ed578f23b1541dde486f8524606d2098"),
        ("controls.rs","d2c9d08993c7bc6c9473987f1b7c25035a0c090053d612bd9ed8c5ccd23bea9e"),
        ("expert.s","9c120e405504da53015533830558839fce20897c99ebf27edfda2b73de0a7613")]:
        t.require(t.digest(layout/name)==expected, "changed "+name)
    hot = (here/"hot.lsrm").read_text()
    direct = hot.replace("remaining w1+8","remaining w1").replace(
        "\t\tsub w1,w1,#8\n\tloop:", "\tloop:").replace(
        "subs w1,w1,#8\n\t\tb.hs loop\n\t\tadd w1,w1,#8",
        "sub w1,w1,#8\n\t\tcmp w1,#8\n\t\tb.hs loop")
    (t.out/"flowline.lsrm").write_text(hot)
    (t.out/"direct.lsrm").write_text(direct)
    (t.out/"prior.lsrm").write_bytes((layout/"flowline.lsrm").read_bytes())
    (t.out/"controls.rs").write_text((layout/"controls.rs").read_text()+"\n"+
                                     (here/"matched.rs").read_text())
    # One branch changes per control. Keep the full instruction layout.
    for arm,old,new in [("ordinary","Bulk","Ordinary"),("straight","Large","Aligned")]:
        text = (layout/"expert.s").read_text()
        before = "    b.hs    LFlo"+old
        t.require(text.count(before)==1,old)
        (t.out/(arm+".s")).write_text(text.replace(before,"    b.hs    LFlo"+new))
        (t.out/(arm+".rs")).write_text((layout/"expert.rs").read_text()
            .replace("expert_flowline",arm+"_flowline").replace("expert.s",arm+".s"))


def stage(image=None):
    def build(k):
        return select(image,None,t.out/(k+".lsrm"),keys[k],k)
    with ThreadPoolExecutor(max_workers=2) as pool:
        rows = dict(zip(keys,pool.map(build,keys)))
    for name in ("source_blake3","ir_hash","witness_blake3","interface_blake3"):
        t.require(len({r[name] for r in rows.values()})==1,name)
    t.require(rows["flowline"]["source_blake3"]==
              "00406e0ba7150ed2cdd1a124006ea58ac80988338134810e2bc3caef6915bd1a","portable source")
    h,d = [rows[k]["group_points"][0] for k in ("flowline","direct")]
    t.require("remaining" not in h and h["remaining_register"]==d["remaining"]==1
              and h["remaining_add"]==8 and "remaining_add" not in d,"counter")
    a,b = rows["flowline"]["words"],rows["direct"]["words"]
    t.require(len(a)==45 and len(b)==44 and a[:10]==[w+32 if j in (1,3) else w for j,w in enumerate(b[:10])] and a[11:29]==b[10:28]
              and a[32:]==b[31:], "changed schedule")
    t.require(a[10]==0x51002021 and a[29:32]==[0x71002021,0x54fffda2,0x11002021]
              and b[28:31]==[0x51002021,0x7100203f,0x54fffd82], "counter or branch changed")
    return rows


def physical(image,hot):
    args = [t.compiler,"query","entry",src,here/"whole.lsrm","--symbol-prefix","expert_",
            "--require-linked-entries",image,"--json"]
    text = t.run(args)
    (t.out/(image.name+".inspection.json")).write_text(text)
    data = json.loads(text)
    words = data["words"]
    rows = data["rows"]
    site = data["linked"]
    t.require(len(words)==len(rows)==239 and data["written"]==data["clobbers"],"coverage")
    t.require(data["proved"] is data["selectable"] is data["runtime_binding_verified"] is False
              and data["pending"]==["access_bounds","termination","equivalence"],"scope")
    t.require(site["image_blake3"]==t.digest(image) and data["symbol"]=="_expert_flowline","image")
    t.require(data["source_blake3"]==hot["source_blake3"],"source")
    t.require(sum(r["instruction"].startswith("mla ") for r in rows)==48,"lane totals")
    rounded = {pc:r["memory"] for pc,r in enumerate(rows)
               if (r.get("memory") or {}).get("unproved_alignment_slack_bytes")}
    t.require(set(rounded)=={169,193,217},"changed aligned-down accesses")
    for pc,m in rounded.items():
        t.require(m["root"]==0 and m["base"]==6 and m["index"] is None and m["store"]
                  and m["bytes"]==32 and m["post"] and m["access_offset"]==0
                  and m["writeback_bytes"]==32 and m["unproved_alignment_slack_bytes"]==15,
                  ("lost width store obligation",pc))
    t.require(hot["words"][11:31]==words[107:127],"different ordinary loop")
    print("physical",image.name,site["address"],len(words),"loop 20/20",flush=True)
    for arm in ["expert","ordinary","straight"]:
        text = (t.out/(image.name+"."+arm+"_flowline.txt")).read_text()
        actual = [int(w,16) for w in re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s+",text,re.M)][:239]
        changed = [pc for pc,(x,y) in enumerate(zip(words,actual)) if x!=y]
        t.require(len(actual)==239 and changed=={"expert":[],"ordinary":[86],"straight":[5]}[arm],
                  (arm,changed))
    for name,pc in [("straight_",5),("ordinary_",86)]:
        t.run([x if x!="expert_" else name for x in args],f"differs at word {pc}")


def run():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen,flush=True)
    prepare()
    rows = stage()
    flags = ["-C","llvm-args=-align-all-functions=6","--crate-type","lib"]
    objects = [obj(t.out/"controls.rs","controls",flags),obj(layout/"expert.rs","expert"),
               obj(t.out/"ordinary.rs","ordinary"),obj(t.out/"straight.rs","straight"),copies(keys,t.out)]
    objects += [t.out/k/"lib.a" for k in keys]
    images, last = [], {}
    for i,order in enumerate([objects,objects[::-1]]):
        image = t.client(order,"schedule"+str(i),
                         ["--cfg","value_trial","--cfg","group_trial","--cfg","frame_trial",
                          "--cfg","layout_trial","--cfg","schedule_trial"])
        print(image.name,t.digest(image),flush=True)
        seen = stage(image)
        addresses = {}
        for k,row in seen.items():
            t.require(row["words"]==rows[k]["words"],k)
            assembly(image,k,row["words"])
            addresses[k] = int(row["linked"]["address"],16)
        controls(image,addresses,arms)
        for arm in arms:
            text = (t.out/(image.name+"."+arm+"_flowline.txt")).read_text()
            t.require(not re.search(r"\bsp\b|\bbl\b|panic",text), "expected leaf "+arm)
        t.require(len(set(addresses.values()))==len(addresses),"merged symbols")
        for k,pc in addresses.items():
            t.require(last.get(k)!=pc,"unmoved "+k)
        last.update(addresses)
        physical(image,seen["flowline"])
        print(t.run([image,src]),flush=True)
        images.append(image)
    for k in keys:
        compose(t.out/k/"selection.lean","flowline")
        (t.out/"flowlinePages.lean").rename(t.out/k/"pages.lean")
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if "--link-only" not in sys.argv:
        costs.measure(t,images,420,cases)
        contrasts(t.out/"schedule-times.csv")


def offsets(rows):
    # Indices relative to each allocation. Absolute residues were swept
    # in the correctness harness but were not logged in the timing CSV.
    from statistics import median
    groups = {(a,b):[] for a in range(4) for b in range(4)}
    for rep,row in enumerate(rows,1):
        groups[rep%4,(rep+rep//16)%4].append(row)
    for (a,b),values in groups.items():
        ratios = [row["ordinary"]/row["straight"] for row in values]
        print("offsets",a,b,len(values),f"{median(ratios):.4f}")


def contrasts(path):
    held = costs.read(path,False,cases)
    cal = costs.read(path.with_name("schedule-calibration.csv"),True,cases)
    primary = []
    for name,n in cases:
        for i in range(2):
            rows = held[i,name,n]
            rust = costs.best(cal[i,name,n],costs.inputs[name][0].split())
            floor = max(.02,costs.spread(rows,"k","same"),costs.spread(rows,rust,"repeat"))
            for a,b in [("k","prior"),("k","direct"),("expert","ordinary"),("ordinary","straight"),
                        ("k",rust),("prior","expert"),("k","expert"),("k","ordinary"),
                        ("k","straight"),("k","matched"),("k","copy"),("other","expert"),("prior","other")]:
                win,text = costs.estimate(rows,a,b,floor)
                print("paired",name,n,i,text)
                if (name,n,a,b)==("dense",4096,"k","prior"):
                    primary.append(win)
            if (name,n)==("dense",4096):
                offsets(rows)
    print("checked vs prior at 4096","win" if primary==[True,True] else "open")


if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1].endswith(".csv"):
        costs.report(Path(sys.argv[1]))
        contrasts(Path(sys.argv[1]))
    else:
        run()
