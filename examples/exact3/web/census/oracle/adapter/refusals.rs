type CensusKey = (String, String, Option<CommandSite>);
type CensusRow = (CensusKey, Vec<u8>);

#[derive(Default)]
pub(crate) struct CensusRefusals(Vec<CensusRow>);

impl CensusRefusals {
    fn retain(&mut self, key: CensusKey, d: Vec<u8>, replace: bool) {
        self.0.push((key,d));
        let mut bytes = Vec::new();
        for ((site,message,command),_) in &self.0 {
            bytes.push(u8::from(command.is_some()) | (u8::from(replace) << 1));
            bytes.extend_from_slice(&u32::try_from(site.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(&u32::try_from(message.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(&command.map_or(0,|(action,_)| action.0).to_le_bytes());
            bytes.extend_from_slice(&command.map_or(0,|(_,pc)| u32::try_from(pc).unwrap()).to_le_bytes());
            bytes.extend_from_slice(site.as_bytes());
            bytes.extend_from_slice(message.as_bytes());
        }
        let mut order = vec![0;self.0.len()];
        let n = k::web_census_refuse(&bytes,&mut order).unwrap();
        let mut payloads: Vec<_> = self.0.drain(..).map(Some).collect();
        self.0.extend(order[..usize::try_from(n).unwrap()].iter().map(|&i| payloads[i as usize].take().unwrap()));
    }

    pub(crate) fn insert(&mut self, key: CensusKey, d: exact_diag::Diagnostic) {
        self.retain(key,serde_json::to_vec(&d).unwrap(),true)
    }
    pub(crate) fn is_empty(&self) -> bool { self.0.is_empty() }
    pub(crate) fn keys(&self) -> impl Iterator<Item=&CensusKey> { self.0.iter().map(|r| &r.0) }
    #[cfg(test)]
    pub(crate) fn values(&self) -> impl Iterator<Item=exact_diag::Diagnostic> + '_ {
        self.0.iter().map(|r| crate::census_issue::decode(&r.1))
    }
    pub(crate) fn first_key_value(&self) -> Option<(&CensusKey,exact_diag::Diagnostic)> {
        self.0.first().map(|r| (&r.0,crate::census_issue::decode(&r.1)))
    }
    fn iter(&self) -> std::slice::Iter<'_,CensusRow> { self.0.iter() }
    pub(crate) fn with_diagnostics(&mut self, mut visit:impl FnMut(&CensusKey,&mut exact_diag::Diagnostic)) {
        for (key,bytes) in &mut self.0 {
            let mut d=crate::census_issue::decode(bytes);
            visit(key,&mut d);
            *bytes=serde_json::to_vec(&d).unwrap();
        }
    }
}
impl std::fmt::Debug for CensusRefusals {
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.0.iter().map(|(key,d)| (key,crate::census_issue::decode(d)))).finish()
    }
}
