"""One checked native call, stopping at the first differing vector block."""
import os, re, subprocess, sys
from pathlib import Path
import run


def replay(path, body, tests):
    names = re.findall(r"^fn (test_\w+)\(",tests,re.M)
    assert names
    calls = "".join(f"\tif not {name}(): return {i}\n" for i,name in enumerate(names,1))
    path.write_text(body+"\n"+tests+"\npub fn ks_shapes_run() -> u32:\n\tfacets fuel\n"+calls+"\treturn 0\n")
    proc = subprocess.run([os.environ["LASER"],"run",path,"--entry","ks_shapes_run"],
                          text=True,capture_output=True)
    if proc.returncode:
        # Distinguish a trap from a wrong result in the negative controls.
        raise RuntimeError(proc.stderr[:1200])
    index = int(proc.stdout)
    return names[index-1] if index else None


if __name__=="__main__":
    path = Path(os.environ["KMUTATE_ROOT"])/"fast.lsrk"
    error = replay(path,run.code(),run.tests())
    if error:
        sys.exit(error)
