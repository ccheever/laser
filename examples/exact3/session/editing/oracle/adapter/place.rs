impl Edit {
    pub(crate) fn relative<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        let raw = edit_path_bytes(path);
        let span = k::ses_edit_relative(edit_path_bytes(&self.entry), raw).unwrap();
        if span == u64::MAX {
            return None;
        }
        Some(Path::new(OsStr::from_bytes(
            &raw[(span >> 32) as usize..span as u32 as usize],
        )))
    }

    pub(crate) fn place(&self) -> crate::api::EditPlace {
        let path = edit_path_bytes(&self.path);
        let mut pool = vec![0; self.before.len() + self.after.len()];
        let mut fields = [0; 4];
        let mut dst = vec![0; 128];
        loop {
            let n = k::ses_edit_place(
                edit_path_bytes(&self.entry),
                path,
                self.before.as_bytes(),
                self.after.as_bytes(),
                self.cut.start.try_into().unwrap(),
                self.cut.end.try_into().unwrap(),
                &mut pool,
                &mut fields,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                assert!(dst.len() < u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            dst.truncate(n.try_into().unwrap());
            let was = dst.split_off(fields[0] as usize);
            return crate::api::EditPlace {
                file: String::from_utf8(dst).unwrap(),
                start: fields[1] as usize,
                end: fields[2] as usize,
                was: String::from_utf8(was).unwrap(),
            };
        }
    }

    pub fn entry_only(&self) -> Result<(), Refusal> {
        let mut dst = vec![0; 128];
        loop {
            let n = k::ses_edit_entry_only(
                edit_path_bytes(&self.entry),
                edit_path_bytes(&self.path),
                &mut dst,
            )
            .unwrap();
            match n {
                0 => return Ok(()),
                -1 => {
                    assert!(dst.len() < u32::MAX as usize);
                    dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                }
                _ => {
                    dst.truncate(n.try_into().unwrap());
                    return Err(Refusal::Target(String::from_utf8(dst).unwrap()));
                }
            }
        }
    }
}
