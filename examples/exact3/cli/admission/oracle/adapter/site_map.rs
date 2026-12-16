pub(super) fn site_id(entry: AdmissionSite) -> [u32;3] {
    match entry {
            AdmissionSite::Node(n) => [0, n.0, 0],
            AdmissionSite::Handler(n, h) => [1, n.0, h.0],
            AdmissionSite::ModuleSource(s) => [2, s.0, 0],
            AdmissionSite::Send(s) => [3, s.0, 0],
            AdmissionSite::Binding(b) => [4, b.0, 0],
            AdmissionSite::NodeBinding(n, b) => [5, n.0, b.0],
            AdmissionSite::Resource(r) => [6, r.0, 0],
        }
}

#[derive(Clone)]
pub(super) struct Sites {
    map: k::XcliAdmissionSites,
    names: Vec<u8>,
    rows: Vec<u32>,
}
// A full row loan does not imply a full key loan. Grow only the
// columns that could have refused this insertion, up to the ABI limit.
fn site_capacity(current: usize, required: usize) -> usize {
    let capacity = k::xcli_admission_capacity(current.try_into().unwrap(), required as u64).unwrap();
    assert!(capacity != 0 || required == 0, "site map exceeds ABI");
    capacity as usize
}

impl Sites {
    pub(super) fn new() -> Self {
        Self { map: k::xcli_site_new().unwrap(), names: Vec::new(), rows: Vec::new() }
    }

    pub(super) fn add(&mut self, key: &str, site: Option<AdmissionSite>) {
        let [tag,a,b] = site.map(site_id).unwrap_or([7,0,0]);
        while !k::xcli_site_add(&mut self.map, &mut self.names, &mut self.rows,
                                key.as_bytes(), tag, a, b).unwrap() {
            let names = site_capacity(self.names.len(), self.map.bytes as usize + 4 + key.len());
            let rows = site_capacity(self.rows.len(), (self.map.rows as usize + 1) * 4);
            assert!(names > self.names.len() || rows > self.rows.len(), "site map exceeds ABI");
            self.names.resize(names, 0);
            self.rows.resize(rows, 0);
        }
    }

    fn ids(&self, ordinal: u32) -> Vec<u32> {
        let mut ids=vec![0; 12];
        loop {
            let n=k::xcli_site_ids(self.map,&self.rows,ordinal,&mut ids).unwrap();
            if n != -1 {
                ids.truncate(usize::try_from(n).unwrap());
                return ids;
            }
            ids.resize(site_capacity(ids.len(), ids.len() + 1), 0);
        }
    }
}
