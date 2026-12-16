"""Use the pinned Rust expressions for the typed portions of stage_path and attach."""
from pathlib import Path

def generate(original):
    source=(original/'game/physics/core/src/tier_sweep_paths.rs').read_text()
    def excerpt(begin,end):
        start=source.index(begin)
        return source[start:source.index(end,start)]
    # Only the host outputs (placements and authored support samples) are
    # supplied by the fixture. Keep the arithmetic and branch order verbatim.
    text=Path(__file__).with_name('flight.rs').read_text()
    return (text.replace('/* bound */',excerpt('let path = Aabb {','if !p.bound.contains'))
                .replace('/* select */',excerpt('anchor.gap = gap(dir);','anchor.depth = slop')+
                         excerpt('anchor.depth = slop','\n    anchor\n'))
                .replace('/* margin */',excerpt('let margin = p.body.radius','let start = if body.p'))
                .replace('/* stationary */',excerpt('body.p == p.body.p && body.rot == p.body.rot && travel',' {\n                continue;')))
