"""One definition per shared value, even across vendored snapshots."""
from pathlib import Path
import sys
import os

ROOT = Path(__file__).resolve().parents[1]
API = Path(os.environ.get("GRAPH_API", ROOT.parent)).resolve()
sys.path.append(str(API/"oracle"))
from run import SOURCES, source
from groups import production, names

os.chdir(API)
sources = list(SOURCES)
for group in ("lengths", "text", "lists", "tree"):
    for path in production(group):
        if path.endswith("/text.lsrk") and "/vendor/base/" in path:
            earlier = next((p for p in sources if "/vendor/base/" in p and p.endswith("/text.lsrk")), None)
            if earlier:
                assert Path(earlier).read_bytes() == Path(path).read_bytes()
                continue
        sources.append(path)
from base import resolve
base_matches=resolve(API,sources)
shared = [source(p) for p in sources]
os.chdir(ROOT)
paths = Path("SOURCES").read_text().split()
peer_abi = ["lists/oracle/"+p+".lsrk" for p in ("probe","child_abi","lane_abi")]
peer_abi.append("text/oracle/shape_abi.lsrk")
peer_abi.append("text/oracle/line_abi.lsrk")
prod = "\n".join([*shared, *(Path(p).read_text() for p in paths)])
abi_source = "\n".join([prod, *((API/f).read_text() for f in peer_abi), Path("oracle/adapter/abi.lsrk").read_text(), Path("oracle/adapter/reuse_abi.lsrk").read_text()])
