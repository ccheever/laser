"""Install the tested line operations, keeping the original stock test module."""
from pathlib import Path

def install(grid, module):
    path=grid/'src/placement.rs'
    src=path.read_text()
    tests=src[src.index('#[cfg(test)]'):]
    for start,stop in [('fn extent_after(', '#[derive(Clone, Copy)]\npub(crate) struct Item'),
                       ('    /// Absolute placement uses', '    pub fn step(')]:
        assert src.count(start)==1 and src.count(stop)==1
        src=src[:src.index(start)]+src[src.index(stop):]
    adapter=Path(__file__).with_name('adapter')/'placement.rs'
    code=adapter.read_text()
    assert code.count('use gd_place as k;')==1
    assert src.endswith(tests)
    path.write_text(src+'\n'+code.replace('use gd_place as k;',f'use {module} as k;'))
