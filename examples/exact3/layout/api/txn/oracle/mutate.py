"""Seed changes to one implementation at a time against the committed cases."""
import os, subprocess, sys, tempfile
from pathlib import Path
here=Path.cwd()
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
if os.environ.get("KMUTATE_ROOT"):
    # Each KMUTATE_ROOT has its own copy of the production manifest.
    with tempfile.TemporaryDirectory(dir=out) as d:
        test=Path(d)/"fault.lsrk"
        original=Path(os.environ["TXN_ORIGINAL"])
        replay=(out/"mutate_replay.lsrk").read_text()
        for path in map(Path,Path("SOURCES").read_text().split()):
            before=(original/path).read_text()
            assert replay.count(before)==1,path
            replay=replay.replace(before,path.read_text())
        test.write_text(replay)
        sys.exit(subprocess.run([os.environ["LASER"],"test",test,"--json"]).returncode)

os.environ["TXN_ORIGINAL"]=str(here)
os.environ["TMPDIR"]=str(out)
if sys.platform=="darwin":os.environ["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py'
for file in sys.argv[1:] or Path("SOURCES").read_text().split():
    subprocess.run(["kmutate",file,"--root",".","--seed","1","--max","6",
        "--out",out/(file+".tsv"),"--run",cmd],check=True)
