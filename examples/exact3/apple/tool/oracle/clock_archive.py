"""Exercise the ignored clockless release-link case without launching a device."""
import hashlib
import json
import os
from pathlib import Path
import platform
import sys
from adapter import overlay

NAME = "timer_free_vector_and_image_list_link_clockless_runners"


def run():
    if platform.system() != "Darwin":
        raise SystemExit("clockless archives need the Apple build tools")
    joined = overlay.work / "joined"
    source = Path("apple/tool/tests/clock_selection.rs")
    original = Path(os.environ["RUST_TREE"])
    body = Path("apple/tool/src/selection.rs")
    if (original/source).read_bytes() != (overlay.tree/source).read_bytes():
        raise ValueError("clock suite was modified")
    if sys.argv[1:] not in (["reference"], ["linked"]):
        raise SystemExit("usage: python3 -B oracle/clock_archive.py reference|linked")
    linked = sys.argv[1] == "linked"
    joined.mkdir(exist_ok=True)
    if ((original/body).read_bytes() != (overlay.tree/body).read_bytes()) != linked:
        raise ValueError("wrong workspace for selected mode")
    digest = None
    if linked:
        digest = hashlib.sha256((joined / "libat.a").read_bytes()).hexdigest()
        os.environ["AT_WORK"] = str(joined)
    os.environ.setdefault("EXACT_APPLE_CATALOGUE_CACHE", str(overlay.work / "catalogue-cache"))
    os.environ.update(CARGO_NET_OFFLINE="true",
                      EXACT_HOURLY_PRODUCTS=str(overlay.work / "clock-products"))
    log = "joined/clock-archive.log"
    stats = overlay.test("exact-apple-tool", ["--exact", "--ignored", NAME], log,
                         target=("--test", "clock_selection"))
    result = dict(mode=sys.argv[1], compiler_pin=os.environ["K_PIN"] if linked else None,
                  archive_sha256=digest,
                  source_sha256=hashlib.sha256((original/source).read_bytes()).hexdigest(),
                  simulator_launched=False, tests=stats)
    if stats["exit"]:
        text = (overlay.work / log).read_text()
        result["failure_output"] = text[max(0, text.rfind("running 1 test")):]
    (joined / "clock-archive.json").write_text(json.dumps(result, indent=2)+"\n")
    if stats["exit"] or stats["passed"] != 1:
        raise SystemExit(1)


if __name__ == "__main__":
    run()
