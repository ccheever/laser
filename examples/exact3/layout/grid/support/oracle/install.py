"""Replace private support bodies and project private API bits only in the overlay."""
from pathlib import Path

def install(grid):
    api=grid.parent/'api/src/ratio.rs'
    with api.open('a') as out:
        out.write("""
impl AspectRatio {
    pub fn gd_support_words(self) -> [u32;2] { [self.width.to_bits(),self.height.to_bits()] }
}
""")
    p=grid/'src/simple_inline/support.rs'
    s=p.read_text()
    a=s.index('#[inline]\npub(super) fn all_zero_edges')
    b=s.index('/// Conservative read-only upper bound',a)
    c=s.index('#[inline]\npub(crate) fn solve_empty_grid_item(',b)
    d=Path('support/oracle/adapter')
    p.write_text(s[:a]+s[b:c]+'\n'+'\n'.join((d/f).read_text() for f in ['inputs.rs','boxes.rs']))
