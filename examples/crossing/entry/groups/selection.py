"""Compile, replay and check the schedules for LLP 0049.017.013.006."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent/"values"))
import replay as old
from replay import t

groups = {
    "lift": ("lift", "laser_", 8, {}, [38]),
    "three": ("lift", "three_", 3, {}, [43]),
    "mixed": ("lift", "mixed_", 3, {12:47}, [46,48]),
    "repair": ("repair", "laser_", 8, {}, [46]),
    "ribbon": ("ribbon", "laser_", 8, {}, [50]),
    "four": ("ribbon", "four_", 4, {}, [40]),
    "sixteen": ("ribbon", "sixteen_", 16, {}, [74]),
    "echo": ("echo", "laser_", 3, {}, [59]),
}
prior = ["lift","select","branch","contribution","ribbon"]


def source(name):
    return here/"echo.lsrk" if name == "echo" else old.source(name)


def choose(key, image=None, refusal=None):
    name, prefix, width, calls, returns = groups[key]
    folder = t.out/((image.name if image else "")+"group-"+key)
    return t.build(key,name,prefix,calls,returns,source(name),here/(key+".lsrm"),
                   t.out/"refused" if refusal else folder,image,refusal,True,width)


def stage(image=None):
    def one(key):
        if key == "strict":
            dest = t.out/((image.name if image else "")+"strict")
            return key,t.select("lift",dest,image)
        if key.startswith("old-"):
            return key,old.choose(key[4:],image)
        return key,choose(key,image)
    keys = [*groups,*("old-"+key for key in prior),"strict"]
    with ThreadPoolExecutor(max_workers=3) as pool:
        rows = dict(pool.map(one,keys))
    for key,row in rows.items():
        ref = rows[row["function"].split(".")[-1]]
        for field in ["source_blake3","ir_hash","witness_blake3"]:
            t.require(ref[field]==row[field],(key,field))
    return rows


def prepare():
    print("compiler BLAKE3",t.digest(t.compiler),flush=True)
    print(t.run(["rustc","-Vv"]),t.run(["sysctl","-n","machdep.cpu.brand_string"]))
    return stage()
