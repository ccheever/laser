"""Adapt the pinned library and part resolver in the scratch Cargo tree."""
from pathlib import Path
import shutil

def install_archive(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_archive.rs')
    lib=src/'lib.rs'
    code=lib.read_text()
    for name,body in {
        'validate_windows_files':'crate::xtc_archive::windows(m)',
        'validate_manifest_structure':'crate::xtc_archive::validate(m,None)',
        'validate_manifest':'crate::xtc_archive::validate(m,Some(target))',
        'digest':'crate::xtc_archive::digest(bytes)',
        'hex':'crate::xtc::xtc_archive_hex(s.as_bytes(),n as u64).unwrap()',
        'safe':'crate::xtc::xtc_archive_safe(name.as_bytes()).unwrap()',
        'archive_executable':'''use std::os::unix::{ffi::OsStrExt,fs::PermissionsExt};
    let leaf=path.file_name().unwrap_or_default().as_bytes();
    crate::xtc::xtc_archive_executable(leaf,target.as_bytes(),metadata.permissions().mode(),true).unwrap()''',
        'component_entry':'crate::xtc_archive::entry(component,target)',
        'compress_archive':'crate::xtc_archive::compress(raw,limit,gzip)',
    }.items():
        code=replace(code,name,'    '+body)
    lib.write_text(code+'\nmod xtc_archive;\n')
    parts=src/'parts.rs'
    code=replace(parts.read_text(),'parts_for','    crate::xtc_archive::parts(usage)')
    code=replace(code,'part_directories','''    core.parts.iter().filter_map(|(name,p)| {
        let directory=f.cache.join(&p.sha256);
        let publish=crate::xtc_archive::show(name,|op| match op {
            1=>std::fs::symlink_metadata(&directory).is_err_and(|e|e.kind()==NotFound),
            2=>directory.join(".complete.json").is_file(),
            _=>unreachable!(),
        });
        publish.then(||(name.clone(),directory))
    }).collect()''')
    parts.write_text(code)
