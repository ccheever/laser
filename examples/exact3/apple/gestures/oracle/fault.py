"""Use a private source and output directory for each mutation."""
from pathlib import Path
import os,shutil,tempfile
from wasm import run

with tempfile.TemporaryDirectory(dir=os.environ["GESTURE_OUT"]) as here:
    shutil.copyfile(Path(os.environ["GESTURE_OUT"])/"types.lsrk",Path(here)/"types.lsrk")
    os.environ["GESTURE_OUT"]=here
    run()
