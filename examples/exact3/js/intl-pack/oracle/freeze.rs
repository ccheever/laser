// One-time ICU data export. Capture individual baked records before BlobBuilder.
#[derive(Default)]
struct BlobBuilder {
    markers: Vec<([u8; 4], bool, Option<u64>, Vec<(String, String, Vec<u8>)>)>,
}
impl BlobBuilder {
    fn new() -> Self {
        Self::default()
    }
    fn register_marker(&mut self, marker: DataMarkerInfo) {
        self.markers.push((
            marker.id.hashed().to_bytes(),
            marker.is_singleton,
            None,
            vec![],
        ));
    }
    fn insert_entry(
        &mut self,
        marker: DataMarkerInfo,
        checksum: Option<u64>,
        locale: &str,
        attr: &str,
        bytes: Vec<u8>,
    ) {
        if marker.is_singleton {
            self.register_marker(marker);
        }
        let m = self.markers.last_mut().unwrap();
        assert_eq!(m.0, marker.id.hashed().to_bytes());
        if let Some(c) = checksum {
            assert_eq!(*m.2.get_or_insert(c), c);
        }
        m.3.push((locale.into(), attr.into(), bytes));
    }
    fn finish(self) -> Result<Vec<u8>, String> {
        let mut hashes = std::collections::BTreeSet::new();
        assert!(self.markers.iter().all(|m| hashes.insert(m.0)));
        postcard::to_allocvec(&self.markers).map_err(|e| e.to_string())
    }
}
fn main() {
    std::fs::write("base.records", pack_base(&PackFilter::default()).unwrap()).unwrap();
    std::fs::write("collation.records", pack_collator(None).unwrap()).unwrap();
}
