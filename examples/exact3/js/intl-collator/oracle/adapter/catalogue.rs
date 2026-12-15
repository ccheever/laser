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
            table.resize(bytes.len() * 2 + 2, 0);
            code = k::jc_open(bytes, &mut table).unwrap();
        }
        if code == 1 {
            return Err("invalid icu.postcard magic header".into());
        }
        if code != 0 {
            let why = [
                "",
                "",
                "Hit the end of buffer, expected more data",
                "Found a varint that didn't terminate. Is the usize too big for this platform?",
                "Found an Option discriminant that wasn't 0 or 1",
                "Found a bool that wasn't 0 or 1",
                "Tried to parse invalid utf-8",
            ][code as usize];
            return Err(format!("decode icu.postcard: {why}"));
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
            self.keys.resize(self.keys.len() + key.len(), 0);
        };
        if slot < 5 {
            let why = [
                "",
                "The given language subtag is invalid",
                "Invalid subtag",
                "Invalid extension",
                "Duplicated extension",
            ][slot as usize];
            return Err(format!("invalid BCP 47 locale `{locale_tag}`: {why}"));
        }
        if slot < 16 {
            return Err(format!("Collator({locale_tag}): missing or invalid data"));
        }
        let mut chars = vec![0; a.len().max(b.len()) * 4];
        let mut left = vec![0; a.len() * 16];
        let mut right = vec![0; b.len() * 16];
        let result = k::jc_compare(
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
            1 => Ok(Ordering::Less),
            2 => Ok(Ordering::Equal),
            3 => Ok(Ordering::Greater),
            _ => Err("invalid input".into()),
        }
    }
}
