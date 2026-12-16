use std::cmp::Ordering;

impl Default for CollatorOptions {
    fn default() -> Self {
        let v = k::jc_default_options().unwrap_or(CollatorSensitivity::Variant as u32);
        Self {
            sensitivity: [
                CollatorSensitivity::Base,
                CollatorSensitivity::Accent,
                CollatorSensitivity::Case,
                CollatorSensitivity::Variant,
            ][(v & 3) as usize],
            numeric: v >= 4,
        }
    }
}
pub struct CollatorCatalogue {
    blob: Vec<u8>,
    table: Vec<u32>,
    state: [u32; 836],
    keys: Vec<u8>,
}
fn abi_error(error: k::LaserError) -> String {
    format!("collator ABI error {error:?}")
}
impl CollatorCatalogue {
    pub fn from_postcard(bytes: &[u8]) -> Result<Self, String> {
        let mut table = vec![0; 512];
        let mut code = k::jc_open(bytes, &mut table).map_err(abi_error)?;
        if code == 7 {
            // Every indexed item consumes at least one byte, in addition to the header.
            table.resize(bytes.len(), 0);
            code = k::jc_open(bytes, &mut table).map_err(abi_error)?;
        }
        if code != 0 {
            let mut msg = vec![0; 128];
            let n = k::jc_open_error(code, &mut msg).map_err(abi_error)?;
            msg.truncate(n as usize);
            return Err(String::from_utf8_lossy(&msg).into_owned());
        }
        table.truncate(2 + table[0] as usize + table[1] as usize);
        Ok(Self {
            blob: bytes.into(),
            table,
            state: [0; 836],
            keys: vec![0; 1024],
        })
    }
    pub fn formatter_builds(&self) -> u64 {
        k::jc_builds(&self.state).unwrap_or_default()
    }
    pub fn cache_len(&self) -> usize {
        k::jc_length(&self.state).unwrap_or_default() as usize
    }
    pub fn compare(
        &mut self,
        locale_tag: &str,
        options: &CollatorOptions,
        a: &str,
        b: &str,
    ) -> Result<Ordering, String> {
        let mut key = vec![0; locale_tag.len()];
        let opt = options.sensitivity as u32 + 4 * u32::from(options.numeric);
        let mut prepare = |keys: &mut [u8]| {
            k::jc_prepare_host(
                &self.blob,
                &self.table,
                locale_tag.as_bytes(),
                opt,
                &mut self.state,
                keys,
                &mut key,
            )
            .map_err(abi_error)
        };
        let mut slot = prepare(&mut self.keys)?;
        if slot == 7 {
            // At most the complete input can be appended to the cached keys.
            let n = (self.keys.len() + locale_tag.len()).min(u32::MAX as usize);
            self.keys
                .try_reserve(n - self.keys.len())
                .map_err(|e| e.to_string())?;
            self.keys.resize(n, 0);
            slot = prepare(&mut self.keys)?;
        }
        if slot >= 1024 {
            // Let rustc apply this build's overflow policy. The cache slot
            // already exists even when this operation unwinds.
            let _ = k::jc_builds(&self.state).map_err(abi_error)? + 1;
            if !k::jc_rollover(&mut self.state).map_err(abi_error)? {
                return Err("invalid build counter".into());
            }
            slot -= 1024;
        }
        if (1..=4).contains(&slot) {
            return Err(format_parts(locale_tag, "", |a, _, dst| {
                k::jp_locale_error(true, a, slot, dst)
            })
            .ok_or("invalid locale diagnostic")?);
        }
        if (8..=16).contains(&slot) || (900..=928).contains(&slot) {
            return Err(
                format_parts(locale_tag, "", |a, _, dst| k::jc_missing(a, slot, dst))
                    .ok_or("invalid collation diagnostic")?,
            );
        }
        if !(20..852).contains(&slot) {
            return Err(format!("invalid formatter slot {slot}"));
        }
        let mut chars = vec![0; a.len().max(b.len()).min(64)];
        let mut left = vec![0; a.len().min(64)];
        let mut right = vec![0; b.len().min(64)];
        fn grow<T: Default + Clone>(
            v: &mut Vec<T>,
            bytes: usize,
            factor: usize,
        ) -> Result<(), String> {
            let limit = bytes.saturating_mul(factor);
            let n = (v.len() * 2).max(bytes).min(limit).min(u32::MAX as usize);
            if n <= v.len() {
                return Err("collation workspace bound violated".into());
            }
            v.try_reserve(n - v.len()).map_err(|e| e.to_string())?;
            v.resize(n, T::default());
            Ok(())
        }
        // At most 17 scalars per decomposition and 31 weights per scalar.
        // Stable ordering may borrow another full run of scalar storage.
        // Each retry strictly increases one of three u32 lengths.
        loop {
            let result = k::jc_attempt(
                &self.blob,
                &self.table,
                &self.state,
                slot,
                a.as_bytes(),
                b.as_bytes(),
                &mut chars,
                &mut left,
                &mut right,
            )
            .map_err(abi_error)?;
            match result {
                1 => return Ok(Ordering::Less),
                2 => return Ok(Ordering::Equal),
                3 => return Ok(Ordering::Greater),
                5 => grow(&mut chars, a.len().max(b.len()), 34)?,
                6 => grow(&mut left, a.len(), 17 * 31)?,
                7 => grow(&mut right, b.len(), 17 * 31)?,
                _ => return Err(format!("invalid comparison status {result}")),
            }
        }
    }
}
