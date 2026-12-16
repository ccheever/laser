"""Run kmutate on a small graph of the actual providers and replay cases."""
from pathlib import Path
import sys
import os
import shutil
import subprocess
from render import lookup
from flow import undo,flow
from messages import messages

edges=Path("oracle/private.lsrk").read_text().split("pub fn test_ses_host_splice_edges")[0]

target=Path(os.environ["CARGO_TARGET_DIR"])
for file,tests in [("lookup",lookup()),("undo",undo()),("style",flow()),("messages",messages()+edges)]:
    if len(sys.argv)>1 and file not in sys.argv[1:]: continue
    dest=target/("sweep_"+file)
    dest.mkdir(exist_ok=True)
    shutil.copyfile("../types.lsrk",dest/"types.lsrk")
    shutil.copyfile("vendor/base/text.lsrk",dest/"text.lsrk")
    for provider in ["fields","number","digest"]:
        shutil.copyfile("vendor/base/"+provider+".lsrk",dest/(provider+".lsrk"))
    paint=Path("../jobs/paint_requests.lsrk").read_text()
    (dest/"jobs.lsrk").write_text(paint[paint.index("@export_abi"):paint.index("fn ses_jobs_copy")])
    shutil.copyfile(file+".lsrk",dest/(file+".lsrk"))
    (dest/"tests").write_text("\n"+tests)
    cmd=f'if [ -f "$LANE_ROOT/lane-env.sh" ]; then source "$LANE_ROOT/lane-env.sh"; fi && cat {file}.lsrk tests > entry.lsrk && "$LASER" test entry.lsrk --json'
    subprocess.run(["kmutate",file+".lsrk","--root",".","--run",cmd,"--jobs","1",
                    "--out",str(target/(file+".tsv"))],cwd=dest,check=True)
