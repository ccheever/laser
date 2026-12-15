from pathlib import Path

def oof(joined=True):
    oracle=Path('frame/oracle')
    s=(oracle/'adapter/oof.rs').read_text()+'\n'+(oracle/'inputs.rs').read_text()
    if joined:
        assert s.count('self.refs.root = Some(')==1
        s=s.replace('self.refs.root = Some(', 'self.refs.put_root(')
    return s

def install(grid, joined=True):
    (grid/'src/oof.rs').write_text(oof(joined))
