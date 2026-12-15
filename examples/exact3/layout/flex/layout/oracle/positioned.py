from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent/"adapter"
def install(src,file):
    p=src/"layout.rs"
    body=change(p.read_text(),"use exact_layout_block::positioned::{PositionedBox, PositionedStep};","use exact_layout_block::positioned::PositionedStep;\nuse cold::PositionedBox;")
    p.write_text(body)
    with (src/"layout/cold.rs").open("a") as f:
        f.write("\n"+(BASE/"positioned_wire.rs").read_text())
        f.write("\n"+(BASE/file).read_text().replace("struct PositionedBox {","pub(super) struct PositionedBox {"))
def trace(src):
    install(src,"positioned_trace.rs")
    view=src.parents[1]/"block/src/positioned.rs"
    if not view.resolve().is_relative_to(src.resolve().parents[1]) or "fx_position_snapshot" in view.read_text():
        raise AssertionError("expected a fresh local block copy")
    with view.open("a") as f:
        f.write("\n"+(BASE/"positioned_view.rs").read_text())
def adapt(src,replace):
    install(src,"positioned_adapter.rs")
