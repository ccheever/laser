"""Wrap the frozen query words as private diagnostic objects only."""
import json,sys
from pathlib import Path
root=Path(sys.argv[1])
shift=int(sys.argv[2])
names = {(): ("feed", "fare"), ("refill",): ("refill",)}[tuple(sys.argv[3:])]
with (root/"private.S").open("x") as f:
    print(".text",file=f)
    for name in names:
        entry=json.loads((root/(name+".json")).read_text())
        sym="_elm_"+name
        if (entry["proved"] is not False or entry["selectable"] is not False
                or entry["symbol"]!=sym or entry["alignment"]!=2**shift):
            raise ValueError("expected the frozen private entry")
        print(".p2align "+str(shift),".globl "+sym,sym+":",sep="\n",file=f)
        for w in entry["words"]:
            print(".long "+hex(w),file=f)
