/// Decode a GUI plan with all tables admitted.
pub fn decode(bytes: &[u8]) -> Result<Self, PlanError> {
    Self::decode_admitted::<{ table_id::ALL_MASK }>(bytes)
}
/// Decode a GUI plan borrowing static storage.
pub fn decode_static(bytes: &'static [u8]) -> Result<Self, PlanError> {
    Self::decode_admitted_static::<{ table_id::ALL_MASK }>(bytes)
}
/// Decode a terminal plan.
pub fn decode_terminal(bytes: &[u8]) -> Result<Self, PlanError> {
    Self::decode_terminal_admitted::<{ table_id::ALL_MASK }>(bytes)
}
/// Decode a snapshot for the requested entry.
pub fn decode_snapshot(bytes: &[u8], entry: &str) -> Result<Self, PlanError> {
    Self::k_decode(bytes, None, table_id::ALL_MASK, 2, entry)
}
/// Decode a GUI plan subject to the supplied table mask.
pub fn decode_admitted<const ADMITTED: u128>(bytes: &[u8]) -> Result<Self, PlanError> {
    Self::k_decode(bytes, None, ADMITTED, 0, "")
}
/// Decode static storage subject to the supplied table mask.
pub fn decode_admitted_static<const ADMITTED: u128>(
    bytes: &'static [u8],
) -> Result<Self, PlanError> {
    Self::k_decode(bytes, Some(bytes), ADMITTED, 0, "")
}
/// Decode a terminal plan subject to the supplied table mask.
pub fn decode_terminal_admitted<const ADMITTED: u128>(bytes: &[u8]) -> Result<Self, PlanError> {
    Self::k_decode(bytes, None, ADMITTED, 1, "")
}
/// Check references and semantic constraints.
pub fn validate(&self) -> Result<(), PlanError> {
    self.validate_admitted::<{ table_id::ALL_MASK }>()
}
/// Check a plan subject to the supplied table mask.
pub fn validate_admitted<const ADMITTED: u128>(&self) -> Result<(), PlanError> {
    crate::codec_k::validate(self, ADMITTED)
}
fn k_decode(
    bytes: &[u8],
    lent: Option<&'static [u8]>,
    mask: u128,
    mode: u32,
    entry: &str,
) -> Result<Self, PlanError> {
    use crate::codec_k::{rejection, span};
    use alloc::borrow::Cow;
    let mut scratch = Vec::new();
    let mut payload = Vec::new();
    let mut owned = Vec::new();
    let mut w = [0; 24 + 3 * table_id::COUNT];
    loop {
        let tag = plan_codec_k::ffi::plan_adapter_decode(
            bytes,
            mask as u64,
            (mask >> 64) as u64,
            mode,
            entry.as_bytes(),
            lent.is_some(),
            &mut scratch,
            &mut w,
            &mut payload,
            &mut owned,
        )
        .unwrap();
        if tag == 0 {
            break;
        }
        if tag == 36 {
            if w[9] as usize > scratch.len() {
                scratch.resize(w[9] as usize, 0);
                continue;
            }
            if w[10] as usize > payload.len() || w[11] as usize > owned.len() {
                payload.resize(w[10] as usize, 0);
                owned.resize(w[11] as usize, 0);
                continue;
            }
        }
        return Err(rejection(tag, &w, bytes));
    }
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| eprintln!("K plan decode returned"));
    let bytes = if lent.is_some() {
        bytes
    } else {
        owned.as_slice()
    };
    let label = |word| String::from_utf8(span(bytes, word).to_vec()).unwrap();
    let storage = |word| {
        if let Some(data) = lent {
            Cow::Borrowed(span(data, word))
        } else {
            Cow::Owned(span(bytes, word).to_vec())
        }
    };
    let id = |word: u64| (word != u64::from(u32::MAX)).then_some(word as u32);
    let at = payload[..w[22] as usize]
        .iter()
        .map(|&v| v as u32)
        .collect();
    let strings = crate::pool::Strings::from_k(storage(w[23]), at);
    let (app_id, snapshot_entry, surface) = (label(w[17]), label(w[18]), label(w[19]));
    let (router, locale, format) = (
        id(w[13]).map(SlotsId),
        id(w[14]).map(SlotsId),
        id(w[15]).map(SlotsId),
    );
    let snapshot_refresh = id(w[16]).map(SourcesId);
    let (kernel_schema_digest, compiler_identity) = (w[11], w[12]);
    let (code, data) = (storage(w[20]), storage(w[21]));
    // PROJECT_ROWS
}
