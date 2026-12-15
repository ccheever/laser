"""Keep Rust declarations and populate the Rust view of K static strings."""
import re
from pathlib import Path


def adapter(entry,original,impl):
    if entry=="gesture_mod":
        head=original[original.index("pub mod arena;"):original.index("/// Presentation after")]
        assert "fn " not in head
        return impl.replace("// DECLARATIONS",head)
    if entry=="gesture_types":
        head=original[original.index("use crate::property::Property;"):]
        head=re.sub(r"^impl [^\n]+\{\n.*?^\}\n","",head,flags=re.M|re.S)
        head=head.replace("impl std::error::Error for GestureError {}","")
        head=head.replace("use std::f64::consts::FRAC_PI_4;","")
        masks=original[original.index("    /// Browser may pan left."):original.index("    /// Constructs a bitmask")]
        assert "fn " not in head and "fn " not in masks
        k=Path("gesture_types.lsrk").read_text().split("fn motion_gesture_spec_reason")[1].split("@export_abi")[0]
        msgs=re.findall('s: b("[^"]+")',k)
        assert len(msgs)==14
        reasons="const REASONS:&[&str]=&["+','.join(msgs)+"];"
        return impl.replace("// DECLARATIONS",head).replace("// MASKS",masks).replace("// REASONS",reasons).replace("// ROWS",Path("oracle/spec_rows.rs").read_text())
    if entry=="gesture_commit":
        head=original[original.index("/// Native scene"):original.index("impl GestureCommit {")]
        assert "fn " not in head
        return impl.replace("// DECLARATIONS",head).replace("// ROWS",Path("oracle/commit_rows.rs").read_text())
    raise ValueError(entry)
