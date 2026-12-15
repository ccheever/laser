use std::cmp::Ordering;

impl Default for CollatorOptions {
    fn default() -> Self {
        let v = k::jc_default_options().unwrap();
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
impl CollatorCatalogue {
    pub fn from_postcard(bytes: &[u8]) -> Result<Self, String> {
        let mut table = vec![0; 512];
        let mut code = k::jc_open(bytes, &mut table).unwrap();
        if code == 7 {
            // Every indexed item consumes at least one byte, in addition to the header.
            table.resize(bytes.len(), 0);
            code = k::jc_open(bytes, &mut table).unwrap();
        }
        if code != 0 {
            let mut msg = vec![0; 128];
            let n = k::jc_open_error(code, &mut msg).unwrap();
            msg.truncate(n as usize);
            return Err(String::from_utf8(msg).unwrap());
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
        k::jc_builds(&self.state).unwrap()
    }
    pub fn cache_len(&self) -> usize {
        k::jc_length(&self.state).unwrap() as usize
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
        let slot = loop {
            let got = k::jc_prepare(
                &self.blob,
                &self.table,
                locale_tag.as_bytes(),
                opt,
                &mut self.state,
                &mut self.keys,
                &mut key,
            )
            .unwrap();
            if got != 7 {
                break got;
            }
            // Both the existing key buffer and a new key are ABI-sized.
            self.keys.resize(self.keys.len() + key.len(), 0);
        };
        if slot < 5 {
            let mut msg = vec![0; locale_tag.len() + 96];
            let n = k::jp_locale_error(true, locale_tag.as_bytes(), slot, &mut msg).unwrap();
            msg.truncate(n as usize);
            return Err(String::from_utf8(msg).unwrap());
        }
        if (8..=16).contains(&slot) || (900..=928).contains(&slot) {
            let mut msg = vec![0; locale_tag.len() + 256];
            let n = k::jc_missing(locale_tag.as_bytes(), slot, &mut msg).unwrap();
            msg.truncate(n as usize);
            return Err(String::from_utf8(msg).unwrap());
        }
        assert!((20..852).contains(&slot));
        let mut chars = vec![0; a.len().max(b.len()).min(64)];
        let mut left = vec![0; a.len().min(64)];
        let mut right = vec![0; b.len().min(64)];
        fn grow<T: Default + Clone>(v: &mut Vec<T>) {
            v.resize((v.len() * 2).max(1), T::default());
        }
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
            .unwrap();
            match result {
                1 => return Ok(Ordering::Less),
                2 => return Ok(Ordering::Equal),
                3 => return Ok(Ordering::Greater),
                5 => grow(&mut chars),
                6 => grow(&mut left),
                7 => grow(&mut right),
                _ => unreachable!("invalid K slot after successful prepare"),
            }
        }
    }
}
