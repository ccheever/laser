"""Retain only the API-facing declarations and import the K adapters."""
from pathlib import Path

def install(grid):
    path=grid/'src/geometry.rs'
    src=path.read_text()
    imports=src[:src.index('pub(crate) fn sides(')]
    parts=[imports]
    for name in ('BoxGeometry','ItemGeometry'):
        part=src[src.index('pub(crate) struct '+name):src.index('impl '+name+' {')]
        assert 'fn ' not in part
        parts.append(part)
    adapter=Path('geometry/oracle/adapter')
    parts.extend((adapter/(name+'.rs')).read_text() for name in
                 ['axes','limits','bounds','construction','natural'])
    if 'pub(crate) fn probe_box(' in src:
        parts.append(src[src.index('pub(crate) fn probe_box('):])
    path.write_text('\n'.join(parts))

def expose(api):
    with (api/'src/ratio.rs').open('a') as f:
        f.write("""
impl AspectRatio {
    pub fn gd_support_words(self) -> [u32;2] { [self.width.to_bits(),self.height.to_bits()] }
}
""")

def projected_flags():
    # The ordinary overlay already exposes this accessor for support.
    # For the isolated geometry test expose it in a disposable copy too.
    import check,shutil,os
    original=check.rust
    target=os.environ["CARGO_TARGET_DIR"]
    tree=check.work/'geometry-tree'
    shutil.copytree(original,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    expose(tree/'layout/api')
    try:
        check.rust=tree
        os.environ["CARGO_TARGET_DIR"]=str(check.work/"projected-target")
        return check.harness()
    finally:
        check.rust=original
        os.environ["CARGO_TARGET_DIR"]=target
