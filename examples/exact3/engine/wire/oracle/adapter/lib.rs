include!(concat!(env!("K_ABI"), "/wire.rs"));
pub mod budget;
pub use budget::*;
pub const PAGE_MODULE: &str = include_str!(concat!(env!("K_ABI"), "/../generator/wire.mjs"));
fn check(r: ffi::WireResult) -> Result<usize, WireError> {
    let n = r.value;
    match r.code {
        0 => Ok(n as usize),
        1..=6 => Err(WireError::Budget(budget::status(r).unwrap_err())),
        7 => Err(WireError::VersionDisagreement {
            expected: r.limit as _,
            got: n as _,
        }),
        8 => Err(WireError::Truncated),
        9 => Err(WireError::TrailingBytes { remaining: n as _ }),
        10 => Err(WireError::UnknownMessage(n as _)),
        11 => Err(WireError::UnknownVariant {
            enum_name: [
                "DeliveryVerdictTag",
                "EffectClassTag",
                "OwnerLife",
                "StrictStateTag",
            ][r.limit as usize],
            value: n as _,
        }),
        12 => Err(WireError::InvalidBool(n as _)),
        13 => Err(WireError::InvalidUtf8),
        _ => panic!("adapter capacity {:?}", r),
    }
}
fn pack(data: &mut Vec<u8>, bytes: &[u8]) -> u64 {
    let span = (data.len() as u64) << 32 | bytes.len() as u64;
    data.extend_from_slice(bytes);
    span
}
fn field(data: &[u8], span: u64) -> Vec<u8> {
    let start = (span >> 32) as usize;
    data[start..start + span as u32 as usize].to_vec()
}
fn encode(id: u32, f: &[u64], data: &[u8]) -> Result<Vec<u8>, WireError> {
    let mut v = vec![0; data.len() + 80];
    let n = check(ffi::wire_encode(id, f, data, &mut v).unwrap())?;
    v.truncate(n);
    Ok(v)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    VersionDisagreement { expected: u16, got: u16 },
    Truncated,
    TrailingBytes { remaining: usize },
    UnknownMessage(u8),
    UnknownVariant { enum_name: &'static str, value: u8 },
    InvalidBool(u8),
    InvalidUtf8,
    Budget(BudgetError),
}
impl From<BudgetError> for WireError {
    fn from(e: BudgetError) -> Self { Self::Budget(e) }
}
