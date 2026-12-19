"""Darwin Arm64 grouped entry comparison. See README for prerequisites."""
import argparse
from pathlib import Path
import re
import struct
from selection import choose, groups, here, old, prepare, prior, source, stage, t

names = ["lift","repair","ribbon","echo"]


def obj(path, name, flags=()):
    dest = t.out/(name+".o")
    t.run(t.rust + list(flags) + ["--emit=obj",path,"-o",dest])
    return dest


def copies(keys=groups, folder=here, expand=lambda s: s):
    # Reassemble the authored instructions using rustc and LLVM, avoiding
    # the compiler's numeric encodings. Scope local labels per procedure.
    asm = []
    for key in keys:
        text = expand((folder/(key+".lsrm")).read_text().split("\tentry:\n")[1])
        for label in re.findall(r"^\t(\w+):$",text,re.M):
            text = re.sub(r"\b"+label+r"\b","L"+key+"_"+label,text)
        asm.append(f".text\n.p2align 6\n.globl _copy_{key}\n.no_dead_strip _copy_{key}\n_copy_{key}:\n"+text)
    path = t.out/"copies.rs"
    path.write_text('#![crate_type="lib"]\ncore::arch::global_asm!(r#"\n'+"".join(asm)+'"#);\n')
    return obj(path,"copies")


def listing(image, fn):
    text = t.run(["llvm-objdump","-d","--disassemble-symbols=_"+fn,image])
    (t.out/(image.name+"."+fn+".txt")).write_text(text)
    return text


def assembly(image, key, words):
    text = listing(image,"copy_"+key)
    found = re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s+",text,re.M)
    t.require([int(x,16) for x in found[:len(words)]]==words,(key,text[:280]))


def inspect(image):
    for fn in ["fast_lift","ordered_lift","scalar_lift","tuned_lift","fast_repair",
               "scalar_repair","select_repair","simple_repair","tuned_repair","fast_ribbon",
               "scalar_ribbon","tuned_ribbon","fast_echo","scalar_echo"]:
        text = listing(image,fn)
        ins = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(.+)$",text,re.M)
        while ins and ins[-1].startswith("nop"):
            ins.pop()
        t.require(ins and "panic" not in text, fn+" "+text[:220])
        vector = bool(re.search(r"\b[vq]\d+",text))
        print(fn,4*len(ins),"vector",vector,"frame",next((i for i in ins if "sp," in i),"-"))
        if fn.startswith(("scalar_", "simple_")):
            t.require(not vector,fn)


def link(rows):
    objects = [t.compile_control(tag) for tag in ["fast","scalar","ordered"]]
    objects += [old.compile_extra(n,s) for n in ["ribbon","select"] for s in [True,False]]
    objects += [obj(here/"echo.rs","echo"),obj(here/"echo.rs","es",
        ["--cfg","scalar","-C","no-vectorize-loops","-C","no-vectorize-slp"])]
    objects += [obj(here/"tuned.rs","tuned"),copies()]
    objects += [t.out/"strict/lib.a"] + [t.out/("values-"+k)/"lib.a" for k in prior]
    objects += [t.out/("group-"+k)/"lib.a" for k in groups]
    images = []
    for i,order in enumerate([objects,objects[::-1]]):
        image = t.client(order,"client"+str(i),["--cfg","value_trial","--cfg","group_trial"])
        print(image.name,"BLAKE3",t.digest(image))
        for k in groups:
            assembly(image,k,rows[k]["words"])
        inspect(image)
        images.append(image)
    return images


def changed_words(image, seen):
    data = image.read_bytes()
    path = t.out/"changed-group"
    for key in groups:
        row = seen[key]
        i = len(row["words"])//2
        changed = bytearray(data)
        struct.pack_into("<I", changed, row["linked"]["file_offset"]+4*i, row["words"][i]^1)
        path.write_bytes(changed)
        choose(key, path, refusal=f"differs at word {i}")
    print(len(groups), "changed group intervals refused", flush=True)


def validate(rows,images):
    previous = {}
    for image in images:
        seen = stage(image)
        for k,row in seen.items():
            link = row["linked"]
            t.require(link["address"] != previous.get(k) and row["words"] == rows[k]["words"],k)
            previous[k] = link["address"]
        print(t.run([image,*map(source,names)]),flush=True)
        changed_words(image, seen)


def main():
    arg = argparse.ArgumentParser()
    arg.add_argument("--rounds",type=int,default=60)
    opts = arg.parse_args()
    frozen = t.digest(t.compiler)
    rows = prepare()
    images = link(rows)
    validate(rows,images)
    t.require(t.digest(t.compiler)==frozen,"compiler changed")
    if opts.rounds:
        from costs import measure
        measure(t,images,opts.rounds)
    print("checked", t.out)


if __name__ == "__main__":
    main()
