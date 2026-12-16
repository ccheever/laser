use crate::blob::extent;
use intl_abi::catalogue::*;

pub struct IntlCatalogue {
    provider: crate::PostcardBlobProvider,
    state: Vec<u64>,
    keys: Vec<u8>,
}

impl IntlCatalogue {
    pub fn provider(&self) -> &crate::PostcardBlobProvider {
        &self.provider
    }
}

fn render_parts(
    dst: &mut Vec<u8>,
    mut call: impl FnMut(&mut [u8], &mut [u8], &mut [u8], &mut [u8]) -> i64,
) -> i64 {
    render(dst, |dst| {
        let size = dst.len();
        call(
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            dst,
        )
    })
}

fn render(dst: &mut Vec<u8>, mut call: impl FnMut(&mut [u8]) -> i64) -> i64 {
    loop {
        let size = dst.len();
        let Ok(capacity) = u32::try_from(size) else {
            return -1;
        };
        let n = call(dst);
        if n != -1 {
            return n;
        }
        let next = usize::try_from(intl_grow(capacity).unwrap()).unwrap();
        if next == 0 || dst.try_reserve(next - size).is_err() {
            return -1;
        }
        dst.resize(next, 0);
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
        (options.abi().0 & 3).try_into().unwrap(),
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
        u32::try_from(scale).map_err(|_| "invalid decimal scale".to_owned())?,
        option(min),
        option(max),
        &mut dst,
    )
    .unwrap();
    if n < 0 {
        return Err(format!("decimal status {n}"));
    }
    Ok(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap())
}

fn locale_error(tag: &str) -> String {
    let id = intl_parse(tag.as_bytes(), false, &mut vec![0; tag.len()]).unwrap();
    let reason = match id {
        1 => "The given language subtag is invalid",
        2 => "Invalid subtag",
        3 => "Invalid extension",
        4 => "Duplicated extension",
        _ => "Invalid locale",
    };
    format!("invalid BCP 47 locale `{tag}`: {reason}")
}
fn marker_id(id: u32) -> String {
    let [a, b, c, d] = id.to_be_bytes();
    format!("DataMarkerId {{ hash: [116, 100, 109, 104, {a}, {b}, {c}, {d}] }}")
}

fn marker_error(context: &str, id: u32, missing: bool) -> String {
    let class = if missing { 2 } else { 1 };
    format!("{context}: {}", data_error(id, class))
}

// K's failure classes (see intl_need in date.lsrk) as ICU's DataError text.
fn data_error(id: u32, class: u64) -> String {
    let marker = marker_id(id);
    match class {
        2 => format!("ICU4X data error: Missing data for marker (marker: {marker})"),
        3 => format!("ICU4X data error: Missing data for identifier (marker: {marker})"),
        6 => format!(
            "ICU4X data error: The data for two markers is not consistent: {} (were they generated in different datagen invocations?) (marker: {marker})",
            marker_id(2837357674)
        ),
        7 => format!("legacy TimezoneMetazonePeriodsV1 data is not supported (marker: {marker})"),
        8 => format!("CurrencyPatternsNoCurrencyV1 data is not supported (marker: {marker})"),
        _ => format!("ICU4X data error: Deserialize (marker: {marker}): postcard"),
    }
}

// The Debug form of icu_datetime's ErrorField for K's kind<<5 | length.
fn error_field(field: u64) -> String {
    let kind = field >> 5;
    let length = field & 31;
    let symbol = match kind {
        0 => "Era".to_string(),
        16..=19 => format!("Year({})", ["Calendar", "Cyclic", "RelatedIso", "Extended"][(kind - 16) as usize]),
        32 | 33 => format!("Month({})", ["Format", "StandAlone"][(kind - 32) as usize]),
        64..=67 => format!(
            "Day({})",
            ["DayOfMonth", "DayOfYear", "DayOfWeekInMonth", "ModifiedJulianDay"][(kind - 64) as usize]
        ),
        80..=82 => format!("Weekday({})", ["Format", "Local", "StandAlone"][(kind - 80) as usize]),
        96..=98 => format!("DayPeriod({})", ["AmPm", "NoonMidnight", "Flexible"][(kind - 96) as usize]),
        112..=114 => format!("Hour({})", ["H11", "H12", "H23"][(kind - 112) as usize]),
        128 => "Minute".to_string(),
        144 | 145 => format!("Second({})", ["Second", "MillisInDay"][(kind - 144) as usize]),
        160..=165 => format!(
            "TimeZone({})",
            ["SpecificNonLocation", "LocalizedOffset", "GenericNonLocation", "Location", "Iso", "IsoWithZ"]
                [(kind - 160) as usize]
        ),
        177..=185 => format!("DecimalSecond(Subsecond{})", kind - 176),
        _ => format!("Unknown({kind})"),
    };
    let length = match length {
        1..=6 => ["One", "Two", "Three", "Four", "Five", "Six"][(length - 1) as usize].to_string(),
        17..=21 => format!(
            "NumericOverride({})",
            ["Hanidec", "Hanidays", "Hebr", "Romanlow", "Jpnyear"][(length - 17) as usize]
        ),
        _ => format!("Unknown({length})"),
    };
    format!("ErrorField(Field {{ symbol: {symbol}, length: {length} }})")
}

// A packed K failure: hash, class, field with its names flag, and an
// earlier field for a conflict. The context names the formatter.
fn load_error(context: &str, e: u64) -> String {
    let id = (e & 0xffff_ffff) as u32;
    let class = (e >> 32) & 15;
    let names = (e >> 49) & 1 == 1;
    let field = (e >> 36) & 8191;
    let previous = (e >> 50) & 8191;
    match class {
        // K found the numbering system that icu_decimal passes to
        // DataMarkerAttributes::from_str_or_panic; Rust panics there.
        9 => panic!("Invalid marker attribute syntax"),
        4 => format!(
            "{context}: A field {} conflicts with a previously loaded field {}.",
            error_field(field),
            error_field(previous)
        ),
        5 => format!("{context}: The field {} symbol is not supported in that length.", error_field(field)),
        _ if names => format!(
            "{context}: Problem loading data for field {}: {}",
            error_field(field),
            data_error(id, class)
        ),
        _ => format!("{context}: {}", data_error(id, class)),
    }
}

fn status(
    n: i64,
    tag: &str,
    code: &[u8],
    value: f64,
    category: u32,
    opts: u32,
) -> Result<usize, String> {
    if n <= -4294967296 {
        let e = n.unsigned_abs();
        let id = (e & 0xffff_ffff) as u32;
        let mut canonical = vec![0; tag.len()];
        let tag = if category == 0 {
            let len = intl_locale(tag.as_bytes(), false, &mut canonical).unwrap() >> 32;
            std::str::from_utf8(&canonical[..usize::try_from(len).unwrap()]).unwrap()
        } else {
            tag
        };
        let notation = (opts >> 2) & 3;
        let name = match category {
            1 => "DateTimeFormatter",
            2 => "PluralRules",
            3 => "ListFormatter",
            4 => "RelativeTimeFormatter",
            _ if id == 4191043914 => "DecimalPercentV1",
            _ if opts & 3 == 2 => {
                let which = if notation == 0 {
                    "CurrencyFormatter"
                } else {
                    "CompactCurrencyFormatter"
                };
                let mut code = code.to_vec();
                base_ascii(&mut code, true).unwrap();
                return Err(load_error(
                    &format!("{which}({tag}, {})", String::from_utf8_lossy(&code)),
                    e,
                ));
            }
            _ if notation == 0 => "DecimalFormatter",
            _ if opts & 3 == 1 => "CompactDecimalFormatter",
            _ if notation == 1 => "CompactDecimalFormatter short",
            _ => "CompactDecimalFormatter long",
        };
        return Err(load_error(&format!("{name}({tag})"), e));
    }
    match n {
        -2 => return Err(locale_error(tag)),
        -5 => {
            let mut bytes = code.to_vec();
            base_ascii(&mut bytes, true).unwrap();
            let canon = String::from_utf8(bytes).unwrap();
            return Err(format!(
                "invalid ISO currency code `{canon}`: Invalid extension"
            ));
        }
        -9 => {
            return Err(format!(
                "invalid decimal {value}: Magnitude or number of digits exceeded"
            ))
        }
        // K found that icu_list's special-case DFA decodes a state
        // short of its encoding; regex-automata panics there.
        -10 => panic!("list special case state out of bounds"),
        _ => {}
    }

    n.try_into().map_err(|_| format!("Intl status {n}"))
}

impl IntlCatalogue {
    pub fn from_postcard(bytes: &[u8]) -> Result<Self, String> {
        let provider = crate::PostcardBlobProvider::from_bytes(bytes)?;
        let mut state = vec![0; 5128];
        let rc = intl_open(&provider.bytes, &provider.index, &mut state).unwrap();
        match rc {
            0 => {}
            1 | 4 => {
                return Err(marker_error(
                    "load IanaParser from icu.postcard",
                    3297959133,
                    rc == 4,
                ))
            }
            7 => return Err(format!("load IanaParser from icu.postcard: {}", data_error(3297959133, 3))),
            8 => return Err(format!("load CaseMapper from icu.postcard: {}", data_error(4057191413, 3))),
            6 => return Err("load IanaParser from icu.postcard: ICU4X data error (marker: DataMarkerId { hash: [116, 100, 109, 104, 196, 146, 220, 221] }): Missing checksum".into()),
            2 | 5 => {
                return Err(marker_error(
                    "load CaseMapper from icu.postcard",
                    4057191413,
                    rc == 5,
                ))
            }
            _ => return Err(format!("Intl open status {rc}")),
        }
        Ok(Self {
            provider,
            state,
            keys: vec![0; 512 * 320],
        })
    }
    pub fn formatter_builds(&self) -> u64 {
        self.state[0]
    }
    pub fn cache_len(&self) -> (usize, usize, usize, usize, usize) {
        let s = &self.state;
        (
            s[1].try_into().unwrap(),
            s[2].try_into().unwrap(),
            s[3].try_into().unwrap(),
            s[4].try_into().unwrap(),
            s[5].try_into().unwrap(),
        )
    }
    pub fn validate_locale(&self, tag: &str) -> Result<(), String> {
        extent(0, tag.len())?;
        if intl_locale(tag.as_bytes(), false, &mut vec![0; tag.len()]).unwrap() == 0 {
            return Err(locale_error(tag));
        }
        Ok(())
    }
    fn reserve(&mut self, tag: &str) -> Result<(), String> {
        let space = extent(self.state[6].try_into().unwrap(), tag.len())?;
        if space > self.keys.len() {
            self.keys
                .try_reserve(space - self.keys.len())
                .map_err(|_| "Intl allocation failed".to_owned())?;
            self.keys.resize(space, 0)
        }
        Ok(())
    }
    fn ensure(&mut self, tag: &str, category: u32, opts: u32, code: &[u8]) -> Result<(), String> {
        self.reserve(tag)?;
        extent(0, code.len())?;
        let n = intl_ensure(
            &self.provider.bytes,
            &self.provider.index,
            tag.as_bytes(),
            category,
            opts,
            code,
            &mut vec![0; tag.len()],
            &mut self.state,
            &mut self.keys,
        )
        .unwrap();
        status(n, tag, code, 0., category, opts).map(|_| ())
    }
    pub fn validate_number_options(
        &mut self,
        tag: &str,
        options: &NumberOptions,
    ) -> Result<(), String> {
        let (o, c) = options.abi();
        self.ensure(tag, 0, (o & 127).try_into().unwrap(), c)
    }
    pub fn validate_list_options(
        &mut self,
        tag: &str,
        kind: ListKind,
        width: ListWidth,
    ) -> Result<(), String> {
        self.ensure(tag, 3, kind as u32 + 4 * width as u32, &[])
    }
    pub fn validate_plural_options(&mut self, tag: &str, kind: PluralKind) -> Result<(), String> {
        self.ensure(tag, 2, kind as u32, &[])
    }
    fn call(
        &mut self,
        tag: &str,
        category: u32,
        opts: u32,
        code: &[u8],
        v: f64,
        precision: (u32, u32),
        text: &[u8],
        ends: &[u32],
        dst: &mut Vec<u8>,
    ) -> Result<usize, String> {
        self.reserve(tag)?;
        extent(0, code.len())?;
        status(
            render_parts(dst, |work, aux, extra, dst| {
                intl_call(
                    &self.provider.bytes,
                    &self.provider.index,
                    tag.as_bytes(),
                    category,
                    opts,
                    code,
                    v.to_bits(),
                    precision.0,
                    precision.1,
                    text,
                    ends,
                    &mut vec![0; tag.len()],
                    &mut self.state,
                    &mut self.keys,
                    work,
                    aux,
                    extra,
                    dst,
                )
                .unwrap()
            }),
            tag,
            code,
            v,
            category,
            opts,
        )
    }
    pub fn format_number(
        &mut self,
        tag: &str,
        options: &NumberOptions,
        value: f64,
    ) -> Result<String, String> {
        let (o, c) = options.abi();
        let mut dst = vec![0; 64];
        let n = self.call(
            tag,
            0,
            (o & 127).try_into().unwrap(),
            c,
            value,
            (
                option(options.min_fraction_digits),
                option(options.max_fraction_digits),
            ),
            &[],
            &[],
            &mut dst,
        )?;
        dst.truncate(n);
        Ok(String::from_utf8(dst).unwrap())
    }
    pub fn select_plural(
        &mut self,
        tag: &str,
        kind: PluralKind,
        value: f64,
    ) -> Result<&'static str, String> {
        let n = self.call(
            tag,
            2,
            kind as u32,
            &[],
            value,
            (256, 256),
            &[],
            &[],
            &mut Vec::new(),
        )?;
        ["zero", "one", "two", "few", "many", "other"]
            .get(n)
            .copied()
            .ok_or("invalid plural data".into())
    }
    pub fn format_list(
        &mut self,
        tag: &str,
        kind: ListKind,
        width: ListWidth,
        items: &[&str],
    ) -> Result<String, String> {
        extent(0, items.len())?;
        let mut text = String::new();
        let mut ends = Vec::new();
        for item in items {
            extent(text.len(), item.len())?;
            text.push_str(item);
            ends.push(text.len().try_into().map_err(|_| "list too long")?);
        }
        let mut dst = vec![0; text.len()];
        let n = self.call(
            tag,
            3,
            kind as u32 + 4 * width as u32,
            &[],
            0.,
            (256, 256),
            text.as_bytes(),
            &ends,
            &mut dst,
        )?;
        dst.truncate(n);
        Ok(String::from_utf8(dst).unwrap())
    }
    pub fn format_relative_time(
        &mut self,
        tag: &str,
        unit: RelativeUnit,
        width: RelativeWidth,
        numeric: RelativeNumeric,
        value: f64,
    ) -> Result<String, String> {
        let mut dst = vec![0; 64];
        let n = self.call(
            tag,
            4,
            unit as u32 * 3 + width as u32 + numeric as u32 * 24,
            &[],
            value,
            (256, 256),
            &[],
            &[],
            &mut dst,
        )?;
        dst.truncate(n);
        Ok(String::from_utf8(dst).unwrap())
    }
    fn case(&self, tag: &str, text: &str, upper: bool) -> Result<String, String> {
        extent(0, tag.len())?;
        extent(0, text.len())?;
        let mut dst = vec![0; text.len()];
        let range = self.state[5127];
        let start = usize::try_from(range & u64::from(u32::MAX)).unwrap();
        let data = &self.provider.bytes[start..start + usize::try_from(range >> 32).unwrap()];
        let n = status(
            render(&mut dst, |dst| {
                intl_case(
                    data,
                    tag.as_bytes(),
                    text.as_bytes(),
                    upper,
                    &mut vec![0; tag.len()],
                    dst,
                )
                .unwrap()
            }),
            tag,
            &[],
            0.,
            0,
            0,
        )?;
        dst.truncate(n);
        Ok(String::from_utf8(dst).unwrap())
    }
    pub fn to_locale_upper_case(&self, tag: &str, text: &str) -> Result<String, String> {
        self.case(tag, text, true)
    }
    pub fn to_locale_lower_case(&self, tag: &str, text: &str) -> Result<String, String> {
        self.case(tag, text, false)
    }
}

impl IntlCatalogue {
    fn date_call(
        &mut self,
        tag: &str,
        opts: &DateTimeOptions,
        epoch: i64,
        validate: bool,
        dst: &mut Vec<u8>,
    ) -> Result<usize, String> {
        let zone = opts.time_zone.as_deref().unwrap_or_default();
        self.reserve(tag)?;
        extent(0, zone.len())?;
        let value = render_parts(dst, |work, aux, extra, dst| {
            intl_local(
                &self.provider.bytes,
                &self.provider.index,
                tag.as_bytes(),
                opts.date_style.map_or(0, |v| v as u32 + 1),
                opts.time_style.map_or(0, |v| v as u32 + 1),
                opts.time_zone.is_some(),
                zone.as_bytes(),
                epoch,
                validate,
                &mut vec![0; tag.len()],
                &mut self.state,
                &mut self.keys,
                work,
                aux,
                extra,
                dst,
            )
            .unwrap()
        });
        match value {
            -6 => Err(format!("unknown IANA timeZone `{zone}`")),
            -7 => Err(format!("timestamp out of range: {epoch}")),
            -1300000..=-700000 => Err(format!(
                "invalid calendar date: The year = {} argument is out of range -9999..=9999",
                -1000000 - value
            )),
            _ => status(value, tag, &[], 0., 1, 0),
        }
    }
    pub fn validate_datetime_options(
        &mut self,
        tag: &str,
        opts: &DateTimeOptions,
    ) -> Result<(), String> {
        self.date_call(tag, opts, 0, true, &mut Vec::new())
            .map(|_| ())
    }
    pub fn format_datetime(
        &mut self,
        tag: &str,
        opts: &DateTimeOptions,
        epoch: i64,
    ) -> Result<String, String> {
        let mut dst = vec![0; 64];
        let n = self.date_call(tag, opts, epoch, false, &mut dst)?;
        dst.truncate(n);
        Ok(String::from_utf8(dst).unwrap())
    }
}

impl Default for NumberOptions {
    fn default() -> Self {
        let value = intl_default(false).unwrap();
        Self {
            style: [NumberStyle::Decimal, NumberStyle::Percent][(value & 3) as usize].clone(),
            notation: [
                NumberNotation::Standard,
                NumberNotation::CompactShort,
                NumberNotation::CompactLong,
            ][((value >> 2) & 3) as usize],
            use_grouping: value & 64 != 0,
            min_fraction_digits: ((value >> 8) & 65535).try_into().ok(),
            max_fraction_digits: (value >> 24).try_into().ok(),
        }
    }
}
impl Default for NumberNotation {
    fn default() -> Self {
        NumberOptions::default().notation
    }
}

impl Default for DateTimeOptions {
    fn default() -> Self {
        use StyleLength::*;
        let lengths = [None, Some(Full), Some(Long), Some(Medium), Some(Short)];
        let value = intl_default(true).unwrap();
        Self {
            date_style: lengths[(value & 7) as usize],
            time_style: lengths[((value >> 3) & 7) as usize],
            time_zone: None,
        }
    }
}
