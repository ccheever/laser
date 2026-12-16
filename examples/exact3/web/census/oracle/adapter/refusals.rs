type CensusKey = (String, String, Option<CommandSite>);
type CensusRow = (CensusKey, Vec<u8>);

#[derive(Default)]
pub(crate) struct CensusRefusals {
    rows:Vec<CensusRow>,
    bytes:Vec<u8>,
    order:std::sync::OnceLock<Vec<u32>>,
}

impl CensusRefusals {
    fn retain(&mut self, key: CensusKey, d: Vec<u8>, replace: bool) {
        let (site,message,command)=&key;
        let bytes=&mut self.bytes;
        bytes.push(u8::from(command.is_some()) | (u8::from(replace) << 1));
        bytes.extend_from_slice(&u32::try_from(site.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&u32::try_from(message.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&command.map_or(0,|(action,_)| action.0).to_le_bytes());
        bytes.extend_from_slice(&command.map_or(0,|(_,pc)| u32::try_from(pc).unwrap()).to_le_bytes());
        bytes.extend_from_slice(site.as_bytes());
        bytes.extend_from_slice(message.as_bytes());
        self.rows.push((key,d));
        self.order.take();
    }

    // K resolves the entire insert history only when a caller requests a view.
    fn indices(&self) -> &[u32] {
        self.order.get_or_init(|| {
            let mut order=vec![0;self.rows.len()];
            let n=k::web_census_refuse(&self.bytes,&mut order).unwrap();
            order.truncate(usize::try_from(n).unwrap());
            order
        })
    }

    fn iter(&self) -> impl Iterator<Item=&CensusRow> {
        self.indices().iter().map(|&i| &self.rows[i as usize])
    }

    pub(crate) fn insert(&mut self, key: CensusKey, d: exact_diag::Diagnostic) {
        self.retain(key,serde_json::to_vec(&d).unwrap(),true)
    }
    pub(crate) fn is_empty(&self) -> bool { self.rows.is_empty() }
    pub(crate) fn keys(&self) -> impl Iterator<Item=&CensusKey> { self.iter().map(|r| &r.0) }
    #[cfg(test)]
    pub(crate) fn values(&self) -> impl Iterator<Item=exact_diag::Diagnostic> + '_ {
        self.iter().map(|r| crate::census_issue::decode(&r.1))
    }
    pub(crate) fn first_key_value(&self) -> Option<(&CensusKey,exact_diag::Diagnostic)> {
        self.iter().next().map(|r| (&r.0,crate::census_issue::decode(&r.1)))
    }
    pub(crate) fn with_diagnostics(&mut self, mut visit:impl FnMut(&CensusKey,&mut exact_diag::Diagnostic)) {
        for i in self.indices().to_vec() {
            let (key,bytes)=&mut self.rows[i as usize];
            let mut d=crate::census_issue::decode(bytes);
            visit(key,&mut d);
            *bytes=serde_json::to_vec(&d).unwrap();
        }
    }
}
impl std::fmt::Debug for CensusRefusals {
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter().map(|(key,d)| (key,crate::census_issue::decode(d)))).finish()
    }
}
