from pathlib import Path

def install(grid, joined=False):
    x=Path('simple/oracle/adapter/simple.rs').read_text()
    if joined:
        assert x.count('guard.as_mut()?.ids[i].is_some()')==1
        x=x.replace('guard.as_mut()?.ids[i].is_some()', 'guard.as_mut()?.has(i)')
    (grid/'src/simple_inline.rs').write_text(x)
