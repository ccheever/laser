"""Does keeping the incoming sum out of SIMD help dependent short calls?"""
from concurrent.futures import ThreadPoolExecutor
from trial_groups import assembly, choose, copies, here, obj, old, source, t

keys = ["lift","repair","seed_lift","seed_repair"]


def check(key, image=None):
    if key.startswith("seed_"):
        name = key[5:]
        dest = t.out/((image.name if image else "")+key)
        return t.build(key,name,"seed_",{},[38 if name=="lift" else 46],source(name),
                       here/(key+".lsrm"),dest,image,None,True,8)
    return choose(key,image)


def stage(image=None):
    with ThreadPoolExecutor(max_workers=2) as pool:
        rows = dict(zip(keys,pool.map(lambda key: check(key,image),keys)))
    for name in keys[:2]:
        for tag in ["source_blake3","ir_hash","witness_blake3"]:
            t.require(rows[name][tag] == rows["seed_"+name][tag],(name,tag))
    return rows


def main():
    from costs import measure, seeded
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3",frozen)
    rows = stage()
    objects = [t.compile_control(tag) for tag in ["fast","scalar","ordered"]]
    objects.extend(old.compile_extra("select",s) for s in [True,False])
    objects += [obj(here/"tuned.rs","tuned"),copies(keys)]
    objects += [t.out/(key if key.startswith("seed_") else "group-"+key)/"lib.a" for key in keys]
    images = []
    last = {}
    for i,order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","seed_trial"]
        image = t.client(order, "seed"+str(i), flags)
        print(image.name,"BLAKE3",t.digest(image))
        seen = stage(image)
        for key in keys:
            pc = seen[key]["linked"]["address"]
            t.require(seen[key]["words"] == rows[key]["words"] and pc != last.get(key),key)
            last[key] = pc
            assembly(image,key,rows[key]["words"])
        print(t.run([image,source("lift"),source("repair")]),flush=True)
        images.append(image)
    t.require(t.digest(t.compiler) == frozen, "compiler changed")
    measure(t,images,60,seeded)


if __name__ == "__main__":
    main()
