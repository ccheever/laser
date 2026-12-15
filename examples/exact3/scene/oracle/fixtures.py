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
