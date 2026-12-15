"""Install the complete placement adapter, keeping the original stock test module."""
import re
from pathlib import Path

def install(grid, module):
    path=grid/'src/placement.rs'
    src=path.read_text()
    tests=src[src.index('#[cfg(test)]'):]
    adapter=Path(__file__).with_name('adapter')/'placement.rs'
    code=adapter.read_text()+'\n'+adapter.with_name('occupancy.rs').read_text()
    maximum=re.findall(r'(?m)^const GD_MAX_GRID_TRACKS: u32=(\d+)$', (adapter.parents[2]/'lines.lsrk').read_text())
    assert len(maximum)==1 and code.count('MAX_GRID_TRACKS: usize = 4096;')==1
    code=code.replace('MAX_GRID_TRACKS: usize = 4096;', 'MAX_GRID_TRACKS: usize = '+maximum[0]+';')
    cells='gd_native::cells' if module=='gd_native::place' else 'gd_place::cells'
    code=code.replace('use gd_place::cells::host::Session;',f'use {cells}::host::Session;')
    assert code.count('use gd_place as k;')==1
    path.write_text(code.replace('use gd_place as k;',f'use {module} as k;')+'\n'+tests)
    assert path.read_text().endswith(tests)
