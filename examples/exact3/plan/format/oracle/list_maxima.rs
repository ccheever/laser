use exact_plan::{TypesId, Value};
use sha2::{Digest, Sha256};
fn pair(name: &str, data: &[u8], result: &[u8]) {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(name).unwrap();
    for x in [data, result] {
        f.write_all(&u32::try_from(x.len()).unwrap().to_le_bytes()).unwrap();
        f.write_all(x).unwrap();
    }
}
pub fn maximum(p: &Plan, id: TypesId) -> Option<std::num::NonZeroU32> {
    let m = p.list_maximum(id);
    pair("maximum", &p.encode(), &[id.0.to_le_bytes(), m.map_or(0, |x| x.get()).to_le_bytes()].concat());
    m
}
pub trait Observation {
    fn observe(&self, p: &Plan, id: TypesId) -> bool;
}
impl Observation for Value {
    fn observe(&self, p: &Plan, id: TypesId) -> bool {
        let yes = self.conforms(p, id);
        let mut data = id.0.to_le_bytes().to_vec();
        data.push(yes.into());
        data.extend(self.to_bytes());
        pair("shape", &p.encode(), &data);
        yes
    }
}
pub fn hashed(data: &[u8]) -> impl std::fmt::LowerHex {
    let digest = Sha256::digest(data);
    pair("digest", data, &digest);
    digest
}
