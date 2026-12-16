"""Use the original closed game definitions beside a typed projection."""
from pathlib import Path
import os

src = (Path(os.environ["RUST_TREE"])/"game/core/src/view.rs").read_text().split("mod reframing_tests {",1)[1]
types = src[src.index("    use std::sync::atomic"):src.index("    struct Scene<")]
here = Path(__file__).parent
Path("closed.rs").write_text("use exact_game_core::*;\nuse math::Pose;\n"+types+(here/"closed.rs").read_text())
