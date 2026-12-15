"""Keep Rust declarations and populate the Rust view of K static strings."""
import re
from pathlib import Path
from groups import inputs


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
        k=inputs()["gesture_types"].read_text().split("fn motion_gesture_spec_reason")[1].split("@export_abi")[0]
        msgs=re.findall('s: b("[^"]+")',k)
        assert len(msgs)==14
        reasons="const REASONS:&[&str]=&["+','.join(msgs)+"];"
        return impl.replace("// DECLARATIONS",head).replace("// MASKS",masks).replace("// REASONS",reasons).replace("// ROWS",Path("oracle/spec_rows.rs").read_text().replace("fn unpack_spec(", "pub(crate) fn unpack_spec("))
    if entry=="gesture_commit":
        head=original[original.index("/// Native scene"):original.index("impl GestureCommit {")]
        assert "fn " not in head
        return impl.replace("// DECLARATIONS",head).replace("// ROWS",Path("oracle/commit_rows.rs").read_text())
    if entry=="gesture_program":
        head=original[:original.index("/// Pure asymmetric")]
        head+=original[original.index("/// Recognizer measurement"):original.index("impl RangeMap {")]
        head+=original[original.index("/// Secondary scalar"):original.index("impl GestureProgram {")]
        head+=original[original.index("/// Output events"):original.index("pub(crate) fn eval_scalar_bounds")]
        assert "fn " not in head
        k=inputs()["gesture_program"].read_text().split("fn motion_program_reason")[1].split("@export_abi")[0]
        msgs=re.findall('s: b("[^"]+")',k)
        assert len(msgs)==32
        reasons="pub(crate) const PROGRAM_REASONS:&[&str]=&["+','.join(msgs)+"];"
        return impl.replace("// DECLARATIONS",head).replace("// REASONS",reasons).replace("// ROWS",Path("oracle/program_rows.rs").read_text().replace("fn program_rows(","pub(crate) fn program_rows("))
    if entry=="gesture_dsl":
        head=original[:original.index("/// Parses and validates")]
        assert "fn " not in head
        k=inputs()["gesture_dsl"].read_text().split("fn motion_dsl_reason")[1].split("@export_abi")[0]
        msgs=re.findall('s: b("[^"]+")',k)
        assert len(msgs)==45
        spec=inputs()["gesture_types"].read_text().split("fn motion_gesture_spec_reason")[1].split("@export_abi")[0]
        spec_msgs=re.findall('s: b("[^"]+")',spec)
        assert len(spec_msgs)==14
        reasons="const DSL_REASONS:&[&str]=&["+','.join(msgs)+"];"
        reasons+="pub(crate) const SPEC_REASONS:&[&str]=&["+','.join(spec_msgs)+"];"
        return impl.replace("// DECLARATIONS",head).replace("// REASONS",reasons)
    if entry=="gesture_script":
        head=original[:original.index("impl GestureScript {")]
        assert "fn " not in head
        return impl.replace("// DECLARATIONS",head.replace("actions: Vec<ScriptAction>","words: Vec<u64>"))
    if entry=="gesture_arena_mod":
        head=original[:original.index("use crate::property::Value;")]
        k=inputs()["gesture_arena_mod"].read_text().split("fn motion_arena_reason")[1].split("fn motion_arena_time")[0]
        msgs=re.findall('s: b("[^"]+")',k)
        assert len(msgs)==6
        reasons="const SAMPLE_REASONS:&[&str]=&["+','.join(msgs)+"];"
        return impl.replace("// IMPORTS",head).replace("// REASONS",reasons).replace("// ROWS",Path("oracle/arena_rows.rs").read_text())
    if entry=="gesture_arena_step":
        return impl
    if entry=="gesture_reorder_mod":
        head=original[original.index("use super::commit"):original.index("const SIBLING_SPRING")]
        head+=original[original.index("/// Live geometry"):original.index("#[derive(Debug, Clone, PartialEq)]\nenum Neighbor")]
        head+=original[original.index("/// One mounted row"):original.index("#[derive(Debug, Clone)]\nstruct ArmedState")]
        assert "fn " not in head
        k=inputs()["gesture_reorder_helpers"].read_text()
        for name,value in re.findall(r"^const MOTION_GESTURE_REORDER_(REORDER_\w+): \w+=(.+)$",k,re.M):
            head=re.sub(r"("+name+r": \w+ = )[^;]+;",lambda m:m[1]+value+";",head)
        return impl.replace("// DECLARATIONS",head).replace("// ROWS",Path("oracle/reorder_rows.rs").read_text())
    if entry in ("gesture_reorder_helpers","gesture_reorder_a11y"):
        return impl
    if entry=="gesture_runtime":
        return impl.replace("// ROWS",Path("oracle/runtime_rows.rs").read_text())
    raise ValueError(entry)
