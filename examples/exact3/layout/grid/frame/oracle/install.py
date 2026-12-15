from pathlib import Path

def oof(joined=True):
    oracle=Path('frame/oracle')
    s=(oracle/'adapter/oof.rs').read_text()+'\n'+(oracle/'inputs.rs').read_text()
    s=s.replace("shared.copied().unwrap_or_default()", "shared.unwrap_or_default()")
    if joined:
        assert s.count('self.refs.root = Some(')==1
        s=s.replace('self.refs.root = Some(', 'self.refs.put_root(')
    return s

def install(grid, joined=True):
    (grid/'src/oof.rs').write_text(oof(joined))
    (grid/'src/lib.rs').write_text(driver(joined))

def driver(joined=True):
    s=Path('frame/oracle/adapter/lib.rs').read_text()+'\n'+Path('frame/oracle/adapter/storage.rs').read_text()
    if joined:
        s=s.replace("mod geometry;", "mod geometry;\nmod wire;")
        for field,replacement in [('retained.len()', 'count() as usize'),('retained.pop()', 'pop()'),('root.take()', 'take_root()')]:
            before='self.refs.'+field
            assert s.count(before)==1,before
            s=s.replace(before,'self.refs.'+replacement)
        assert s.count("self.refs.retained.is_empty()")==1
        s=s.replace("self.refs.retained.is_empty()", "(self.refs.count()==0)")
    return s
