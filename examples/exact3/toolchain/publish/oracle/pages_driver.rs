#[cfg(unix)]
impl PreparedCatalog {
    fn xtc_install_pages(&self, origin: &File) -> Result<()> {
        let count = self.history_pages.len().try_into().unwrap();
        let mut state = [0; 3];
        let mut result = Ok(());
        let mut dir = None;
        loop {
            let request = crate::xtc::xtc_publish_pages(count, result.is_ok(), &mut state).unwrap();
            result = match request {
                1 => ensure_subdir(origin, CATALOG_DIR).map(|d| dir = Some(d)),
                514 => {
                    let (hash, data) = &self.history_pages[state[1] as usize];
                    let mut buf = vec![0; hash.len() + 4];
                    let n = crate::xtc::xtc_publish_page_name(hash.as_bytes(), &mut buf).unwrap();
                    let name = std::str::from_utf8(&buf[..n as usize]).unwrap();
                    install_immutable_file(dir.as_ref().unwrap(), name, data)
                }
                3 => {
                    drop(dir.take());
                    ensure_subdir(origin, crate::trust_publish::TRUST_SUBDIR).map(|d| dir = Some(d))
                }
                260 => install_atomic_file(dir.as_ref().unwrap(), CATALOG_FILE, &self.head_bytes),
                5 => return Ok(()),
                6 => return Err(result.unwrap_err()),
                _ => unreachable!("invalid page operation {request}"),
            };
        }
    }
}
