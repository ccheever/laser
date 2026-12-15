"""Instrument only OS effects of the private session dependency."""
from pathlib import Path
src=Path('cx.rs').read_text()
for old,new in [
    ('use std::{fs,io,path::{Path,PathBuf}};', 'use std::{io,path::{Path,PathBuf}};'),
    ('path: &Path) -> Option<PathBuf>', 'path: &Path, mode: u32, reply: &Path, seen: &mut PathBuf) -> Option<PathBuf>'),
    ('fs::symlink_metadata(path)', 'mock_metadata(mode)'),
    ('.canonicalize()','; *seen=parent.to_owned(); let parent=mock_canonicalize(mode,reply)'),
    ('parent.is_dir()', '(mode==4)'),
]:
    assert src.count(old)==1,old
    src=src.replace(old,new)
Path('missing_reference.rs').write_text(src+'''
fn mock_metadata(mode:u32)->io::Result<()>{
    match mode {
        0=>Ok(()),1=>Err(io::ErrorKind::PermissionDenied.into()),
        _=>Err(io::ErrorKind::NotFound.into())
    }
}
fn mock_canonicalize(mode:u32,reply:&Path)->io::Result<PathBuf>{
    if mode==2 {Err(io::ErrorKind::NotFound.into())} else {Ok(reply.into())}
}
''')
