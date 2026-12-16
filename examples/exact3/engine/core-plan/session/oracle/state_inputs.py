"""Keep the original erased state accessors and resize transaction."""
from pathlib import Path
import shutil


def fixtures(pin, work):
    src = pin / "engine/core-plan/src"
    state = (src / "state.rs").read_text()
    begin = state.index("#[derive(Default)]\nstruct MountedState<")
    end = state.index("pub struct Session<", begin)
    (work / "stock_state.rs").write_text(state[begin:end])
    font = (src / "state/root_font.rs").read_text()
    alias = font[font.index("pub(super) type WithFont"):font.index("impl<const DATA:")]
    start = font.index("impl<const SELECT: u32> MountedState")
    first = font[start:font.index("    pub(super) fn effective", start)]
    last = font[font.index("    pub(super) fn resized(",start):]
    (work / "stock_parts.rs").write_text(alias+first+last)
    shutil.copy(Path(__file__).with_name("state_reference.rs"), work)
