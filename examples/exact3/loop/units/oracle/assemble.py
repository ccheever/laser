"""Stage the same catalog overlay for the lead's combined static library."""
import os
from pathlib import Path
import shutil
import sys
import driver

dest = Path(sys.argv[1])
driver.prepare_adapter(Path(os.environ['RUST_TREE']).resolve(),dest)
shutil.copyfile(Path(sys.argv[2])/'abi/units.rs',dest/'loop/src/lo_abi.rs')
