"""Replay the original Tide entries and tuned Sprig against the shared tests."""
from pathlib import Path
import os
import shutil
import sys
import tempfile

HERE = Path(__file__).resolve().parent
STARTS = Path(os.environ.get("STARTS", HERE.parent/"starts")).resolve()
sys.path.insert(0,str(STARTS))
import replay as shared


def main():
    with tempfile.TemporaryDirectory() as directory:
        w = Path(directory)
        tide = STARTS.parent/"alternate"
        controls = shared.controls(w)
        inputs = w/"cases.bin"
        shared.log(shared.cases.write(inputs))
        tool = tide/"tide"
        for src in ("refused-split.src","refused-partition.src","overlap.src"):
            shutil.copyfile(tide/"carried.lock",w/"carried.lock")
            shutil.copyfile(HERE/"tide"/src,w/src)
            shared.run([*shared.PYTHON,"tide.py","build",w/src,"-o",w/"bad.o"],tool,reject=True)
        images = []
        for name,src in [("carry",tool/"alternate.tide"),("unfold",tide/"carried.tide"),
                         ("accumulate",HERE/"tide/extra.src")]:
            obj = w/(name+".o")
            shared.run([*shared.PYTHON,"tide.py","build",src,"-o",obj],tool)
            if shared.entries(w,obj)!={name}:
                raise ValueError(name)
            for order in ("forward","reverse"):
                exe = shared.link(w,[*controls,obj],order)
                kept = w/(name+"-"+order)
                exe.rename(kept)
                shared.run([*shared.PYTHON,"tide.py","check",src,kept],tool)
                shared.test(kept,inputs)
                if name=="carry":
                    images.append(("Tide",order,kept))
        program = w/"sprig.src"
        source = (STARTS/"open/public.src").read_text().split("fn solve(",1)[0]
        program.write_text(source+(HERE/"open/adjacent.src").read_text())
        tool = STARTS/"open"
        obj = w/"sprig.o"
        shared.run([*shared.PYTHON,"build.py",program,obj],tool)
        if shared.entries(w,obj)!={"carry","unfold","compose","solve"}:
            raise ValueError("missing public program")
        for order in ("forward","reverse"):
            exe = shared.link(w,[*controls,obj],order)
            shared.run([*shared.PYTHON,"check.py",program,exe],tool)
            shared.test(exe,inputs)
            images.append(("Sprig-adjacent",order,exe))
        shared.time_all(images,inputs,15)


if __name__=="__main__":
    main()
