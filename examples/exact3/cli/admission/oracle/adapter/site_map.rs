fn site_id(entry: AdmissionSite) -> [u32;3] {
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
impl Sites {
    pub(super) fn new() -> Self {
        Self { map: k::xcli_site_new().unwrap(), names: Vec::new(), rows: Vec::new() }
    }

    pub(super) fn add(&mut self, key: &str, site: Option<AdmissionSite>) {
        let [tag,a,b] = site.map(site_id).unwrap_or([7,0,0]);
        while !k::xcli_site_add(&mut self.map, &mut self.names, &mut self.rows,
                                key.as_bytes(), tag, a, b).unwrap() {
            self.names.resize((2*self.names.len()).max(128),0);
            self.rows.resize((2*self.rows.len()).max(32),0);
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
            ids.resize(2*ids.len(),0);
        }
    }
}
