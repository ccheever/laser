"""Replace only the identified geometry routines and retain the rest in Rust."""
from pathlib import Path

def install(grid):
    file = grid/'src/geometry.rs'
    src = file.read_text()
    for start, end in [
        ('pub(crate) fn sides(', 'pub(crate) struct BoxGeometry'),
        ('pub(crate) fn item_alignment(', 'pub(crate) struct ItemGeometry'),
        ("    /// Baseline from the item's logical start", '\n}\n\npub(crate) fn box_edges('),
    ]:
        assert src.count(start)==1 and src.count(end)==1
        src = src[:src.index(start)]+src[src.index(end):]
    file.write_text(src+'\n'+Path('geometry/oracle/adapter/axes.rs').read_text())
