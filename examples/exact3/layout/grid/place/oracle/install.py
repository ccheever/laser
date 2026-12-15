"""Install the tested line operations, keeping the original stock test module."""
from pathlib import Path

def install(grid, module):
    path=grid/'src/placement.rs'
    src=path.read_text()
    tests=src[src.index('#[cfg(test)]'):]
    for start,stop in [('fn extent_after(', '#[derive(Clone, Copy)]\npub(crate) struct Item'),
                       ('    /// Absolute placement uses', '    pub fn step('),
                       ('    fn advance(&mut self, span:', '\n}\n\nenum Phase'),
                       ('#[derive(Default)]\nstruct Occupancy', 'pub(crate) struct Placement'),
                       ('    fn probe(&self, mut candidate:', '\n}\n\n#[cfg(test)]')]:
        assert src.count(start)==1 and src.count(stop)==1
        src=src[:src.index(start)]+src[src.index(stop):]
    mark=src.index('            Phase::Mark(mut candidate) => {')
    placed=src.index('            Phase::Placed => {',mark)
    src=src[:mark]+"""            Phase::Mark(candidate) => {
                let index = self.queue[self.group][self.index];
                self.phase = self.scan_cells(candidate, self.items[index], true)?;
                if matches!(self.phase, Phase::Placed) {
                    self.items[index].start = candidate.start;
                }
            }
"""+src[placed:]
    adapter=Path(__file__).with_name('adapter')/'placement.rs'
    code=adapter.read_text()+'\n'+adapter.with_name('occupancy.rs').read_text()
    cells='gd_native::cells' if module=='gd_native::place' else 'gd_place::cells'
    code=code.replace('use gd_place::cells::host::Session;',f'use {cells}::host::Session;')
    assert code.count('use gd_place as k;')==1
    assert src.endswith(tests)
    path.write_text(src+'\n'+code.replace('use gd_place as k;',f'use {module} as k;'))
