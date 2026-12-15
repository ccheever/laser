"""Install both full modules for cargo, or selected probes for the old rustc harvest."""
from pathlib import Path

def install(grid,readers=False):
    if (grid.parent/'api/src').is_dir():
        from runpy import run_path
        full=Path('geometry/oracle/full')
        if not readers: run_path(str(full/'api.py'))['access'](grid.parent.parent)
        src=grid/'src'
        for name in ('geometry','wire'):
            body=(full/'adapter'/(name+'.rs')).read_text()
            (src/(name+'.rs')).write_text(body.replace('gd_native::gd_geometry_call','gd_native::geo::gd_geometry_call'))
        with (src/'lib.rs').open('a') as out:
            print("\nmod wire;",file=out)
        return
    # The private natural_box budget probe requires the original private method.
    file = grid/'src/geometry.rs'
    src = file.read_text()
    for start, end in [
        ('pub(crate) fn sides(', 'pub(crate) struct BoxGeometry'),
        ('// CSS Grid 2 §11.5 excludes', 'pub(crate) struct ItemGeometry'),
        ("    /// Baseline from the item's logical start", '\n}\n\npub(crate) fn box_edges('),
        ('pub(crate) fn box_edges(', "fn min_h_unbounded("),
        ('#[inline]\npub(crate) fn non_scrolling_overflow(', 'pub(crate) fn natural_grid_item('),
    ]:
        assert src.count(start)==1 and src.count(end)==1
        src = src[:src.index(start)]+src[src.index(end):]
    adapters=Path('geometry/oracle/adapter')
    file.write_text(src+'\n'+(adapters/'axes.rs').read_text()+'\n'+(adapters/'limits.rs').read_text()+'\n'+(adapters/'bounds.rs').read_text())
