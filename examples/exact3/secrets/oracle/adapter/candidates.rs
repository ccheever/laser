        pub(in crate::file) fn candidates(&self,current:&str)->io::Result<crate::file::SymlinkTraversal> {
            use std::os::unix::ffi::OsStrExt as _;
            use crate::file::{FileIdentity,SymlinkTraversal};
            let mut names=SymlinkTraversal::new()?;
            let dir=self.pin()?;
            for entry in fs::Dir::read_from(&dir)? {
                let entry=entry?;
                let raw=entry.file_name().to_bytes();
                if crate::k::sec_prune(current.as_bytes(),raw).unwrap_or(false) {
                    let path=std::path::Path::new(std::ffi::OsStr::from_bytes(raw));
                    names.note(path,None,FileIdentity{device:0,index:0},false)?;
                }
            }
            Ok(names)
        }
