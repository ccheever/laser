pub(crate) fn stat_changes(
    root: &Path,
    mut listing: &str,
    mut dirty: BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
    use std::os::unix::fs::MetadataExt;
    while !listing.is_empty() {
        let mut r = [0;2];
        let attempt=crate::inventory::lo_inventory_stat(listing.as_bytes(),&[],&mut r).unwrap();
        match attempt {
            1=>return Err("invalid index stat entry".into()),
            2=>return Err("invalid index stat fields".into()),
            4=>(),
            _=>panic!("invalid stat response"),
        }
        let name=&listing[..r[0] as usize];
        let clean=fs::symlink_metadata(root.join(name)).is_ok_and(|m|{
            let fields=[m.ctime() as u64,m.ctime_nsec() as u64,m.mtime() as u64,m.mtime_nsec() as u64,
                m.dev(),m.ino(),m.uid() as u64,m.gid() as u64,m.len()];
            crate::inventory::lo_inventory_stat(listing.as_bytes(),&fields,&mut r).unwrap()==0
        });
        if clean {dirty.remove(name);} else {dirty.insert(name.to_string());}
        listing=&listing[r[1] as usize..];
    }
    Ok(dirty)
}
