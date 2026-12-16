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
    blob: Box<[u8]>,
    // Reusable scratch space. K overwrites every index word before use.
    table: Box<[u32]>,
    session: std::cell::RefCell<k::host::Session>,
}
fn abi_error(error: impl std::fmt::Debug) -> String {
    format!("collator ABI error {error:?}")
}
impl CollatorCatalogue {
    pub fn from_postcard(bytes: &[u8]) -> Result<Self, String> {
        let mut s = k::host::Session::new(1).map_err(abi_error)?;
        s.create(0).map_err(abi_error)?;
        let mut table = vec![0; 512];
        let mut code = s.open(0, bytes, 0, &mut table).map_err(abi_error)?;
        if code == 7 {
            table.resize(s.size(0).map_err(abi_error)? as usize, 0);
            code = s.open(0, bytes, 0, &mut table).map_err(abi_error)?;
        }
        if code != 0 {
            let mut msg = vec![0; 128];
            let n = k::jc_open_error(code, &mut msg).map_err(abi_error)?;
            msg.truncate(n as usize);
            return Err(String::from_utf8_lossy(&msg).into_owned());
        }
        table.truncate(s.size(0).map_err(abi_error)? as usize);
        Ok(Self {
            blob: bytes.into(),
            table: table.into(),
            session: s.into(),
        })
    }
    pub fn formatter_builds(&self) -> u64 {
        self.session.borrow_mut().builds(0).unwrap_or_default()
    }
    pub fn cache_len(&self) -> usize {
        self.session.borrow_mut().length(0).unwrap_or_default() as usize
    }
    pub fn compare(
        &mut self,
        locale_tag: &str,
        options: &CollatorOptions,
        a: &str,
        b: &str,
    ) -> Result<Ordering, String> {
        let s = self.session.get_mut();
        let mut chars = vec![0; 64];
        let mut left = vec![0; 64];
        let mut right = vec![0; 64];
        let mut resume = false;
        loop {
            let result = s
                .turn(
                    0,
                    &self.blob,
                    &mut self.table,
                    locale_tag.as_bytes(),
                    options.sensitivity as u32,
                    options.numeric,
                    a.as_bytes(),
                    b.as_bytes(),
                    resume,
                    &mut chars,
                    &mut left,
                    &mut right,
                )
                .map_err(abi_error)?;
            resume = true;
            match result {
                1 => return Ok(Ordering::Less),
                2 => return Ok(Ordering::Equal),
                3 => return Ok(Ordering::Greater),
                5 => chars.resize(s.size(0).map_err(abi_error)? as usize, 0),
                6 => left.resize(s.size(0).map_err(abi_error)? as usize, 0),
                7 => right.resize(s.size(0).map_err(abi_error)? as usize, 0),
                8 => {
                    // Apply the host's overflow setting after K inserted the new slot.
                    let _ = s.builds(0).map_err(abi_error)? + 1;
                }
                1025..=1028 => {
                    return Err(format_parts(locale_tag, "", |a, _, dst| {
                        k::jp_locale_error(true, a, result - 1024, dst)
                    })
                    .ok_or("invalid locale diagnostic")?)
                }
                1032..=1040 | 1924..=1952 => {
                    return Err(format_parts(locale_tag, "", |a, _, dst| {
                        k::jc_missing(a, result - 1024, dst)
                    })
                    .ok_or("invalid collation diagnostic")?)
                }
                _ => return Err(format!("invalid comparison status {result}")),
            }
        }
    }
}
