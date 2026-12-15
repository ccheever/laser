"""Join only what is needed by record calls and the standalone backends."""
from pathlib import Path
import os
import re
import subprocess
import sys

here = Path(__file__).resolve().parents[1]
scratch = Path(os.environ["LANE_ROOT"]) / "scratch"


def assemble():
    subprocess.run([sys.executable, here / "vendor/tables/assemble.py"], check=True)
    paths = [here / "vendor/base/002/text.lsrk", scratch / "tables.lsrk",
             here / "shared.lsrk", here / "core/work.lsrk", here / "core/grapheme.lsrk"]
    source = "\n".join(re.sub('^from "shared.lsrk" import .*$', '', p.read_text(), flags=re.M)
                       for p in paths)
    # Only the adapter uses these typed calls. Rust supplies validated chars and str.
    source = re.sub(r"^fn (te_grapheme_(?:step|advance|start|new)|te_work_due_chunk)\(",
                    r"@export_abi\npub fn \1(", source, flags=re.M)
    (scratch / "engine.lsrk").write_text(source)
    return source


if __name__ == "__main__":
    assemble()
