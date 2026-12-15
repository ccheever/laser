"""Extract inputs from the Rust tests, preserving fixture construction and assertions."""
import os
from pathlib import Path
src = Path(os.environ["LANE_ROOT"]) / "rust/scene"
reorder = (src / "src/reorder_payload.rs").read_text()
cases = reorder.split("#[test]\n    fn parses_valid_reorder_drop_payloads_and_refuses_malformed()",1)[1]
Path("payload.rs").write_text("fn payload_fixtures() " + cases.rsplit("}",1)[0])
tabs = (src/"tests/unbound_tabs.rs").read_text().split("use exact_scene::*;")[1]
tabs = tabs.replace("#[test]", "").replace("    let mut s = Snapshot", "    capture(&t);\n    let mut s = Snapshot")
Path("tabs.rs").write_text(tabs)

# Compile the original EXGL fixture constructors and Rust test body.
# Only intercept the public calls that carry wire bytes.
exgl = (src / "tests/exgl_wire.rs").read_text()
cases = exgl[exgl.index("fn sample_v3_doc"):exgl.index("#[test]\nfn exgl_kotlin")]
cases = cases.replace("#[test]\nfn exgl_rust_roundtrip_v1_v2_v3_and_malformed_seeds()", "pub fn run()")
Path("exgl_cases.rs").write_text(cases)
