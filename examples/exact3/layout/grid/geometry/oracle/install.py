"""Replace only the identified geometry routines and retain the rest in Rust."""
from pathlib import Path

def install(grid):
    file = grid/'src/geometry.rs'
    src = file.read_text()
    for start, end in [
        ('pub(crate) fn sides(', 'pub(crate) struct BoxGeometry'),
        ('pub(crate) fn item_alignment(', 'pub(crate) struct ItemGeometry'),
        ("    /// Baseline from the item's logical start", '\n}\n\npub(crate) fn box_edges('),
        ('pub(crate) fn box_edges(', "/// Resolve a grid item's inline border-box width"),
        ('/// Apply container-level inline intrinsic sizing keywords', 'pub(crate) fn clamp_stretch('),
        ('pub(crate) fn row_dependent_ratio(', 'fn min_h_unbounded('),
        ('#[inline]\npub(crate) fn non_scrolling_overflow(', 'pub(crate) fn natural_grid_item('),
    ]:
        assert src.count(start)==1 and src.count(end)==1
        src = src[:src.index(start)]+src[src.index(end):]
    adapters=Path('geometry/oracle/adapter')
    file.write_text(src+'\n'+(adapters/'axes.rs').read_text()+'\n'+(adapters/'limits.rs').read_text())
