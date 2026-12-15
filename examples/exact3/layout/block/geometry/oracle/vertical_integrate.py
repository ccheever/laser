"""Exercise the native bridge separately from the unmodified Rust suites."""
import hashlib
import lzma
from pathlib import Path
from run import suite, tmp
from vertical_collect import unpack
from test_calls import exercised
from vertical_overlay import vertical


def integrated_driver(link):
    vertical(tmp/"parity",True,integrated=True)
    counts,log=suite("parity","block",link,["--lib","lb_extra_vertical"])
    answers=b"".join(unpack(log))
    assert counts["passed"]==1 and counts["failed"]==0
    assert counts["calls"]=={"vertical_flow":500,"vertical_overflow":504}
    assert answers==lzma.decompress(Path("geometry/oracle/vertical.bin.xz").read_bytes())
    return dict(counts=counts,sha256=hashlib.sha256(answers).hexdigest(),feature_suite_calls=exercised(link))
