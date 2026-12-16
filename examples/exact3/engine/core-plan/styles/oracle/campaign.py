"""Run each fault against its committed replay, in a fresh kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys

for name in sys.argv[1:]:
    dest=Path(os.environ["CARGO_TARGET_DIR"])/(name+"-mutations.tsv")
    cmd=['kmutate',name+'.lsrk','--root','.','--run',
         'source "$LANE_ROOT/lane-env.sh" && ./check.sh replay '+name,'--out',str(dest)]
    if os.environ.get("STYLES_SAMPLES"):
        cmd+=["--max", os.environ["STYLES_SAMPLES"]]
    result=subprocess.run(cmd)
    if dest.exists():
        Path("oracle",name+"-mutations.tsv").write_bytes(dest.read_bytes())
    print(name,result.returncode,flush=True)
