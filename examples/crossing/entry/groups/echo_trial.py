"""Challenge Echo separately without pooling or replacing the primary rounds."""
from costs import measure, unrolled
from trial_groups import assembly, choose, copies, here, listing, obj, source, t
import re


def main():
    frozen = t.digest(t.compiler)
    print("compiler BLAKE3", frozen, flush=True)
    row = choose("echo")
    objects = [
        obj(here/"echo.rs","echo"),
        obj(here/"echo.rs","es",["--cfg","scalar","-C","no-vectorize-loops","-C","no-vectorize-slp"]),
        obj(here/"unroll.rs","unroll"),copies(),t.out/"group-echo/lib.a",
    ]
    images = []
    last = None
    for i, order in enumerate([objects,objects[::-1]]):
        flags = ["--cfg","value_trial","--cfg","group_trial","--cfg","echo_trial"]
        image = t.client(order, "echo"+str(i), flags)
        print(image.name,"BLAKE3",t.digest(image))
        assembly(image,"echo",row["words"])
        checked = choose("echo",image)
        pc = checked["linked"]["address"]
        t.require(checked["words"] == row["words"] and pc != last, "replay")
        last = pc
        for name in ["fast_echo","scalar_echo","rust_three","rust_four","rust_six","rust_eight"]:
            text = listing(image,name)
            ins = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(.+)$",text,re.M)
            while ins and ins[-1].startswith("nop"):
                ins.pop()
            t.require(ins and "panic" not in text and not any(x.startswith("bl\t") for x in ins),name)
            print(name,4*len(ins),"bytes","vector",bool(re.search(r"\b[vq]\d+",text)),
                  "frame",next((x for x in ins if "sp," in x),"-"))
        print(t.run([image,source("echo")]),flush=True)
        images.append(image)
    t.require(t.digest(t.compiler) == frozen, "compiler changed")
    measure(t,images,60,unrolled)


if __name__ == "__main__":
    main()
