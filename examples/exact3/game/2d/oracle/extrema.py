"""Replay the same special values through Rust at every audited optimization level."""
from pathlib import Path

def compare(run,work,crate):
    anchor=(crate/'src/hud.rs').read_text()
    anchor=anchor[anchor.index('pub enum HudAnchor {'):anchor.index('/// A solid or translucent')]
    report=(crate/'src/report.rs').read_text().split('pub(super) fn place_one<')[1]
    corners=report[report.index('let mut rect'):report.index('let center =')]
    corners=corners.replace('view.project(posed.pose.transform(Vec3::new(lx, ly, 0.0)))?', 'project(lx,ly)')
    assert 'view.project' not in corners
    code=Path(__file__).with_suffix('.rs').read_text()
    code=code.replace('// ANCHOR','#[derive(Clone, Copy)]\n'+anchor).replace('// CORNERS',corners)
    (work/'extrema.rs').write_text(code)
    results={}
    for level in ('0','1','2','3','s','z'):
        run('rustc','--edition=2021','-Copt-level='+level,'--extern','k=libg2_native.rlib','extrema.rs','-o','extrema')
        counts=list(map(int,run('./extrema').split()))
        assert len(counts)==4 and min(counts[:2])>=1000000
        results[level]=dict(zip(['anchors','projections','anchor_zero_diffs','projection_zero_diffs'],counts))
    return results
