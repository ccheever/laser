use exact_engine_api::{Site, Source};
use fields_bindings::{ce_site_error, ce_site_node, ce_site_read, ce_site_sources};

pub(super) struct DevelopmentSites {
    data: Vec<u8>,
    entries: Vec<u32>,
    files: Vec<u32>,
}

impl DevelopmentSites {
    pub(super) fn read(bytes: &[u8], plan: &[u8]) -> Result<Self, String> {
        // Each entry occupies 37 fixed bytes and at least one path byte.
        let mut entries = vec![0; 1 + bytes.len() / 38];
        let status = ce_site_read(bytes, plan, &mut entries).unwrap();
        if status != 0 {
            let mut msg = [0; 96];
            let n = ce_site_error(status, &mut msg).unwrap();
            return Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap());
        }
        Ok(Self {
            data: bytes.to_vec(),
            files: vec![0; entries.len()],
            entries,
        })
    }

    pub(super) fn sources(&self) -> Vec<String> {
        (0..self.files[0])
            .map(|i| {
                let span = ce_site_sources(&self.data, &self.files, i).unwrap();
                let start = (span >> 32) as usize;
                let end = start + span as u32 as usize;
                String::from_utf8(self.data[start..end].to_vec()).unwrap()
            })
            .collect()
    }

    pub(super) fn node_site(&mut self, declaration: u32) -> Option<Site> {
        let mut row = [0; 4];
        let status = ce_site_node(
            &self.data,
            &self.entries,
            declaration,
            &mut self.files,
            &mut row,
        )
        .unwrap();
        if status == 5 {
            return None;
        }
        assert_eq!(status, 0);
        let [declaration, file, start, end] = row;
        Some(Site {
            declaration: Some(declaration),
            source: Source { file, start, end },
            tokens: Vec::new(),
            contract_revision: None,
            instance: None,
        })
    }
}

#[cfg(test)]
fn sha256(data: &[u8]) -> [u8; 32] {
    let mut digest = [0; 32];
    assert_eq!(fields_bindings::base_sha256(data, &mut digest).unwrap(), 32);
    digest
}
