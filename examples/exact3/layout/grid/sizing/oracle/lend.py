"""Source edits that let the stock-based drivers and the overlay lend coverage."""
from pathlib import Path

ARG = "coverage: &crate::placement::Placement,"
READ = "coverage.covered_line(axis, line)"
FRAME = "let coverage = self.placement.as_ref().unwrap().coverage[axis].as_ref();"

def once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

def adapter(code):
    # Drivers built on the stock sources borrow the harness map instead.
    assert READ in code
    return once(code, ARG, "coverage: &crate::lend::Placement<'_>,")

def frame(lib):
    # The stock frame keeps its map. Lend it through the same accessor.
    return once(lib, FRAME, "let coverage = &crate::lend::Placement(self.placement.as_ref().unwrap().coverage[axis].as_ref());")

def install(src):
    # Copy the fixture next to a stock-based driver crate.
    (src/"lend.rs").write_text(Path("oracle/lend.rs").read_text())
