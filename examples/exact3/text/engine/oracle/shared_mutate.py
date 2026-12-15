"""Run an isolated sibling mutation sample with the actual importing tests."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parents[1]
for name in sys.argv[2:]:
    base=Path(os.environ["TMPDIR"])/"fault_checks/shared"/name
    folder=base/"root"
    folder.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(here/"shared.lsrk",folder/"shared.lsrk")
    shutil.copyfile(here/"paint/ends.lsrk",folder/"ends.lsrk")
    for source in (here/"shared").glob("*.lsrk"):
        shutil.copyfile(source,folder/source.name)
    command='"$LASER" test '+name+'_test.lsrk --target=native64 --json'
    if os.environ.get("LANE_ROOT"):
        command='source "$LANE_ROOT/lane-env.sh" && '+command
    subprocess.run(["kmutate",folder/(name+".lsrk"),"--root",folder,"--seed","1","--jobs","1",
        "--timeout","420","--max",sys.argv[1],"--out",base/"results.tsv","--run",command],check=True)
