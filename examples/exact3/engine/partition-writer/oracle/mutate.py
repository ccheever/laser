"""Rejoin the mutated copy and replay exactly the saved tests and data."""
import os,tempfile
from laser_test import replay
from pathlib import Path
from join import source

tests=(Path(os.environ['PW_WORK'])/'vectors.lsrk').read_text()
with tempfile.TemporaryDirectory() as work:
    target=Path(work)/'mutant.lsrk'
    target.write_text(source()+'\n'+tests)
    try:
        raise SystemExit(int(bool(replay(target,expected_failure=False))))
    except (ValueError, AssertionError) as error:
        # Never credit a timeout, invalidated entry or driver error as a kill.
        with (Path(os.environ["PW_WORK"])/"invalid.log").open("a") as out:
            print(str(error)[:600],file=out)
        raise SystemExit(0)
