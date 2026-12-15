"""Bypass the session group's turn gates, document entry, optional binding
verdicts and the window's state, queues, members and seek plan with the K
port: lib.rs, stepped.rs, document.rs and window.rs are replaced in the
scratch copy by the adapter's, which make.py and make_window.py generate from
the unmodified sources there with asserted replacements. The generated files
are built here, not kept in the repository. Nothing else changes."""
from pathlib import Path
import subprocess
import sys
here = Path(__file__).resolve().parent
src = Path("workspace/engine/core/src")
for script in ["make.py", "make_window.py"]:
    subprocess.run([sys.executable, str(here / script), str(src)], check=True)
