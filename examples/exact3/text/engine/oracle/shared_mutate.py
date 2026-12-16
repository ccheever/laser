"""Run an isolated sibling mutation sample with the actual importing tests."""
from pathlib import Path
import os
import shutil
from mutate import launch
import sys

here = Path(__file__).resolve().parents[1]
if len(sys.argv)<3:
    sys.exit("usage: shared_mutate.py LIMIT CHANGED_MODULE [CHANGED_MODULE ...]")
for name in dict.fromkeys(sys.argv[2:]):
    base=Path(os.environ["TMPDIR"])/"fault_checks/shared"/name
    folder=base/"root"
    folder.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(here/"shared.lsrk",folder/"shared.lsrk")
    shutil.copyfile(here/"paint/ends.lsrk",folder/"ends.lsrk")
    for source in (here/"shared").glob("*.lsrk"):
        shutil.copyfile(source,folder/source.name)
    launch("shared/"+name, base, folder, sys.argv[1],
           '"$LASER" test '+name+'_test.lsrk --target=native64 --native-timeout-ms 3600000 --json')
