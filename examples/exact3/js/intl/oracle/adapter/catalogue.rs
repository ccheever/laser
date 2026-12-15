use intl_abi::catalogue::*;

pub struct IntlCatalogue {
    provider: crate::PostcardBlobProvider,
}

impl IntlCatalogue {
    pub fn provider(&self) -> &crate::PostcardBlobProvider {
        &self.provider
    }
}

fn option(value: Option<u8>) -> u32 {
    value.map(u32::from).unwrap_or(256)
}

impl NumberOptions {
    fn abi(&self) -> (u64, &[u8]) {
        let (style, code): (u64, &[u8]) = match &self.style {
            NumberStyle::Decimal => (0, &[]),
            NumberStyle::Percent => (1, &[]),
            NumberStyle::Currency { code, display } => {
                (2 | ((*display as u64) << 4), code.as_bytes())
            }
        };
        (
            style
                | ((self.notation as u64) << 2)
                | ((self.use_grouping as u64) << 6)
                | (u64::from(option(self.min_fraction_digits)) << 8)
                | (u64::from(option(self.max_fraction_digits)) << 24),
            code,
        )
    }
}
impl PartialEq for NumberOptions {
    fn eq(&self, other: &Self) -> bool {
        let (a, x) = self.abi();
        let (b, y) = other.abi();
        intl_equal(a, b, x, y).unwrap()
    }
}

fn resolved_fraction_digits(options: &NumberOptions) -> (Option<u8>, Option<u8>) {
    let v = intl_fractions(
        options.abi().0 as u32 & 3,
        options.notation as u32,
        option(options.min_fraction_digits),
        option(options.max_fraction_digits),
    )
    .unwrap();
    ((v & 65535).try_into().ok(), (v >> 16).try_into().ok())
}

fn f64_to_decimal_scaled(
    value: f64,
    scale: i16,
    min: Option<u8>,
    max: Option<u8>,
) -> Result<String, String> {
    let mut dst = [0; 660];
    let n = intl_scaled(
        value.to_bits(),
        scale as u32,
        option(min),
        option(max),
        &mut dst,
    )
    .unwrap();
    if n < 0 {
        return Err(format!("decimal status {n}"));
    }
    Ok(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
}
