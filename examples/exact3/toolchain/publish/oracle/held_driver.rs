impl<'a> Pending<'a> {
    fn xtc_new(origin: &'a File, dir: &File, path: PathBuf, bytes: &[u8]) -> Result<Option<Self>> {
        let (kind, size) = match look(dir, &path)? {
            Held::Nothing => (4, 0),
            Held::File(n) => (5, n),
            Held::Other => (6, 0),
        };
        let mut op = crate::xtc::xtc_publish_held(kind, size, 0, &[], bytes).unwrap();
        if op == 1 {
            let read = read_at(dir, &path, bytes.len() as u64, "immutable", "toolchain.io");
            let reply = if read.is_ok() { 1 } else { 2 };
            op = crate::xtc::xtc_publish_held(kind, size, reply, read.as_deref().unwrap_or(&[]), bytes).unwrap();
        }
        let seen = match op {
            2 => return Ok(None),
            3 => None,
            4 => Some("other bytes"),
            5 => Some("something else"),
            _ => unreachable!(),
        };
        Ok(Some(Self(path, Staged::new(origin, bytes)?, bytes.len(), seen)))
    }
}
