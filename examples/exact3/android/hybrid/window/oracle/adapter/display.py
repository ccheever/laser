"""Build the Plan owner's diagnostic formatter beside the joined archive."""
import os
from pathlib import Path
import subprocess
import sys

group = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(group/"vendor/plan/codec/oracle"))
from source import source
Path("display.lsrk").write_text(source("", ["plan_semantics_display"]))
subprocess.run([os.environ["LASER"],"build","display.lsrk","--release","--lean",
                "--static-lib","libahdisplay.a","--emit-abi","displayabi",
                "--symbol-prefix","ahwindowdisplay_"],check=True)
