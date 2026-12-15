"""Explicitly run the ignored local archive/link tests in a joined checkout."""
from adapter import overlay
import hashlib
import json
import os
from pathlib import Path
import platform
import sys

NAMES = (
    "canvas_input_archive_omits_the_captured_constructors",
    "hello_session_archives_omit_unselected_reply_and_seek",
    "canvas_product_needs_registry_rows_for_list_window_and_seek",
)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run():
    if platform.system() != "Darwin":
        raise SystemExit("the three release-link fixtures target macOS")
    if sys.argv[1:] not in (["reference"], ["linked"]):
        raise SystemExit("usage: python3 -B oracle/archives.py reference|linked")
    linked = sys.argv[1] == "linked"
    joined = overlay.work / "joined"
    joined.mkdir(exist_ok=True)
    path = Path("apple/tool/src/selection_tests.rs")
    original = Path(os.environ["RUST_TREE"]) / path
    assert original.read_bytes() == (overlay.tree / path).read_bytes()
    body = path.with_name("selection.rs")
    stock = (Path(os.environ["RUST_TREE"])/body).read_bytes()
    assert ((overlay.tree/body).read_bytes() != stock) == linked
    if linked and not (joined/"libat.a").is_file():
        raise RuntimeError("missing joined library")
    flags = ["--ignored", *("selection::tests::"+v for v in NAMES)]
    # The build script and nested C compilation both need the joined header.
    if linked:
        os.environ["AT_WORK"] = str(joined)
    os.environ.update(CARGO_NET_OFFLINE="true",
                      EXACT_HOURLY_PRODUCTS=str(overlay.work / "archive-products"))
    log = "joined/archives.log"
    stats = overlay.test("exact-apple-tool", flags, log)
    output = (overlay.work / log).read_text()
    receipt = dict(mode=sys.argv[1], source=str(path),
                   source_sha256=digest(original), archive_sha256=digest(joined / "libat.a") if linked else None,
                   tests=stats, observations=[s for s in output.splitlines()
                       if s.startswith("test selection::tests::") or s.startswith("test result:")],
                   simulator_launched=False)
    if stats["exit"]:
        start = output.rfind("running 3 tests")
        receipt["failure_output"] = output[max(0, start):]
    (joined / "archives.json").write_text(json.dumps(receipt, indent=2)+"\n")
    if stats["exit"] or stats["passed"] != len(NAMES):
        raise SystemExit(1)


if __name__ == "__main__":
    run()
