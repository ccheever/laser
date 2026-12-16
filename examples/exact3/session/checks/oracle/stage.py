"""Keep borrowed arenas local only in the joined, custom-stack module."""
from pathlib import Path
import runpy


def stage(dest,mode,report):
    source=runpy.run_path("oracle/sampling/stage.py")["stage"](dest,mode,report)
    if mode!="joined":
        return source
    # The combined test suite sets -zstack-size. Wasm builds with that
    # option cannot link arena loans between modules. Keep types imported.
    for name in ("hits","fault_errors"):
        path=dest/(name+".lsrk")
        declaration,body=path.read_text().split("\n",1)
        assert declaration.startswith('from "types.lsrk" import ')
        assert declaration.split(" import ")[1] in ("SesHit","SesSpan")
        source="\n".join(line for line in source.splitlines()
                         if not line.startswith(f'from "{path.name}" import '))+"\n"
        path.unlink()
        # The helpers belong to this module only and have no foreign ABI.
        at=next(i for i,line in enumerate(source.splitlines()) if not line.startswith("from "))
        at=sum(len(line)+1 for line in source.splitlines()[:at])
        source=source[:at]+body.replace("pub fn ses_", "fn ses_")+"\n"+source[at:]
    return source
