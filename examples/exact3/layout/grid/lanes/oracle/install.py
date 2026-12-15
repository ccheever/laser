from pathlib import Path

def install(grid):
    path=grid/'src/lanes.rs'
    original=path.read_text()
    header=original[:original.index('/// Determine the grid')].replace('use crate::style::{as_self, resolve_alignment};','')
    helpers='\n'.join(Path('lanes/oracle/adapter',f+'.rs').read_text() for f in ('pick','rules'))
    frame=original[original.index('#[derive(Clone, Copy)]\nstruct LanesItem'):]
    path.write_text(header+helpers+'\n'+frame)
