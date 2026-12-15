// Included inside capture for the ordinary format fixtures.
use exact_plan::{builder::PlanBuilder, bytes::Reader, TypesId, Value};
pub trait PlanProbe {
    fn tap_validate(&self) -> Result<(), PlanError>;
    fn tap_structure(&self) -> Vec<u8>;
}
impl PlanProbe for Plan {
    fn tap_validate(&self) -> Result<(), PlanError> {
        let r = self.validate();
        save(12, 0, &self.encode(), &[], r.as_ref().err().map(|e| format!("{e:?}")).unwrap_or_default());
        r
    }
    fn tap_structure(&self) -> Vec<u8> {
        let bytes = self.structure();
        save(13, 0, &self.encode(), &bytes, String::new());
        bytes
    }
}
pub trait Finish {
    fn tap_finish(self) -> Result<Plan, PlanError>;
}
impl Finish for PlanBuilder {
    fn tap_finish(self) -> Result<Plan, PlanError> {
        let before = self.plan().encode();
        record(14, 0, &before, self.finish())
    }
}
pub trait Shape {
    fn tap_conforms(&self, p: &Plan, ty: TypesId) -> bool;
}
impl Shape for Value {
    fn tap_conforms(&self, p: &Plan, ty: TypesId) -> bool {
        let answer = self.conforms(p, ty);
        let wire = p.encode();
        let mut data = u32::try_from(wire.len()).unwrap().to_le_bytes().to_vec();
        data.extend(wire);
        data.extend(self.to_bytes());
        save(15, ty.0.into(), &data, &[answer.into()], String::new());
        answer
    }
}
pub fn value(b: &[u8]) -> Result<Value, PlanError> {
    let v = Value::from_bytes(b);
    match &v {
        Ok(x) => save(16, 0, b, &x.to_bytes(), String::new()),
        Err(e) => save(16, 0, b, &[], format!("{e:?}")),
    }
    v
}
pub fn read_value(r: &mut Reader<'_>) -> Result<Value, PlanError> {
    let bytes = r.clone().bytes(r.remaining()).unwrap();
    let v = Value::decode(r);
    let pos = r.position() as u128;
    match &v {
        Ok(x) => save(17, pos, bytes, &x.to_bytes(), String::new()),
        Err(e) => save(17, pos, bytes, &[], format!("{e:?}")),
    }
    v
}
pub fn count(bytes: &[u8]) -> Result<usize, PlanError> {
    let n = Reader::new(bytes).count();
    assert!(bytes[4..].iter().all(|&b| b==0));
    match &n {
        Ok(v) => save(18, bytes.len() as u128, &bytes[..4], &(*v as u64).to_le_bytes(), String::new()),
        Err(e) => save(18, bytes.len() as u128, &bytes[..4], &[], format!("{e:?}")),
    }
    n
}
pub fn jump(asm: exact_plan::asm::Asm) -> Vec<u8> {
    let bytes = asm.finish();
    save(19, 0, &[], &bytes, String::new());
    bytes
}
pub fn digest() -> u64 {
    let x = exact_plan::FORMAT_DIGEST;
    save(20, 0, &[], &x.to_le_bytes(), String::new());
    x
}
