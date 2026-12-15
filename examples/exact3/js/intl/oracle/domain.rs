// Identical public calls on the pinned crate and the K-backed consumer.
// Each output names its input to make the first difference reproducible.
use exact_js_intl_catalogue::*;
use icu_provider::{buf::BufferMarker, prelude::*};
use CurrencyDisplay::*;
use NumberNotation::*;
use NumberStyle::*;
use StyleLength::*;

fn date(
    c: &mut IntlCatalogue,
    t: &str,
    d: Option<StyleLength>,
    h: Option<StyleLength>,
    z: &str,
    x: i64,
) {
    let o = DateTimeOptions {
        date_style: d,
        time_style: h,
        time_zone: (!z.is_empty()).then(|| z.to_owned()),
    };
    println!(
        "date {t} {d:?} {h:?} {z} {x} {:?} {:?}",
        c.validate_datetime_options(t, &o),
        c.format_datetime(t, &o, x)
    );
}
fn num(c: &mut IntlCatalogue, t: &str, style: NumberStyle, notation: NumberNotation, x: f64) {
    let o = NumberOptions {
        style,
        notation,
        ..Default::default()
    };
    println!(
        "number {t} {:?} {notation:?} {x:?} {:?}",
        o.style,
        c.format_number(t, &o, x)
    );
}
fn money(code: &str, display: CurrencyDisplay) -> NumberStyle {
    Currency {
        code: code.to_owned(),
        display,
    }
}
fn cases(c: &mut IntlCatalogue) {
    for t in [
        "zh-TW",
        "zh-Hant",
        "zh-HK",
        "zh-Hant-u-ca-roc",
        "zh",
        "zh-TW-u-hc-h23",
    ] {
        for h in 0..24 {
            date(c, t, None, Some(Short), "", h * 3600000);
        }
    }
    for (t, d, h, z, x) in [
        (
            "en",
            Some(Medium),
            Medium,
            "America/Montevideo",
            -2000000000000,
        ),
        ("en", Some(Medium), Medium, "Africa/Monrovia", 0),
        ("de", Some(Medium), Medium, "Europe/Berlin", -2500000000000),
        (
            "en",
            Some(Medium),
            Medium,
            "America/New_York",
            -2800000000000,
        ),
        ("pt-PT", Some(Full), Short, "Europe/Athens", -62135596800000),
        (
            "en-u-nu-zzzz",
            Some(Short),
            Long,
            "America/Regina",
            -1955795409951,
        ),
        ("en", Some(Short), Long, "America/Whitehorse", -536457600000),
        ("en", None, Full, "America/Fort_Wayne", -651579694241),
        ("es-419", None, Short, "Atlantic/Madeira", -459122716139),
        ("de-CH", Some(Full), Long, "Portugal", -488963328672),
        ("en", Some(Medium), Medium, "America/Boise", -1594939543740),
    ] {
        date(c, t, d, Some(h), z, x);
    }
    for t in [
        "en-u-rg-thai",
        "en-u-rg-thzzzz",
        "en-u-sd-thai",
        "en-US-u-rg-thai",
        "ps-u-sd-abc",
        "fa-u-sd-abc",
        "th-u-sd-abc",
        "th-u-rg-uszzzz",
        "ps-u-rg-abc",
        "dmh-AF-u-rg-deva",
        "ps",
        "fa",
        "th",
        "en-u-rg-irzzzz",
    ] {
        date(c, t, Some(Medium), None, "", 1700000000000);
        date(c, t, Some(Short), Some(Short), "", 1700000000000);
    }
    for t in ["he-u-ca-hebrew", "en-u-ca-hebrew"] {
        date(c, t, Some(Medium), None, "", -225101774791148);
        date(c, t, Some(Full), None, "", -368395001507207);
        date(c, t, Some(Full), Some(Long), "PST8PDT", -329388777496035);
    }
    for x in [951782400000, -11670998400000, 13574563200000] {
        date(c, "en", Some(Long), Some(Medium), "", x);
    }
    for t in [
        "ar-u-nu-arab",
        "ar",
        "ar-SA",
        "ar-u-nu-latn",
        "fa",
        "fa-u-nu-latn",
    ] {
        for n in [Standard, CompactShort, CompactLong] {
            for display in [Code, Symbol, NarrowSymbol] {
                num(c, t, money("USD", display), n, -398.);
            }
        }
        num(c, t, money("USD", Symbol), Standard, 12.5);
        num(c, t, money("CHF", NarrowSymbol), CompactShort, 958.);
        for x in [9999., 9999.999, 10000.] {
            num(c, t, Decimal, CompactLong, x);
        }
        num(c, t, Percent, CompactShort, 99.5);
    }
    for x in [999999999., 1000000000., 999999999999.] {
        num(c, "es", Decimal, CompactShort, x);
    }
    num(c, "es", Percent, CompactShort, 99999999.);
}
fn marker(name: &'static str, single: bool) -> DataMarkerInfo {
    let mut m =
        DataMarkerInfo::from_id(icu_provider::marker::DataMarkerId::from_name(name).unwrap());
    m.is_singleton = single;
    m
}
fn fallback(p: &PostcardBlobProvider, all: bool) {
    let test = marker("FallbackV1", false);
    let likely = marker("LocaleLikelySubtagsLanguageV1", true);
    let parents = marker("LocaleParentsV1", true);
    let raw = |info| {
        DynamicDataProvider::<BufferMarker>::load_data(p, info, DataRequest::default())
            .unwrap()
            .payload
            .get()
            .to_vec()
    };
    let strict = marker("FallbackStrictV1", false);
    let a = raw(likely);
    let b = raw(parents);
    let encode = |a: &[u8], b: &[u8]| {
        let mut builder = BlobBuilder::new();
        for (n, loc) in ["und", "en-001", "und-Hant", "sr-Latn"]
            .into_iter()
            .enumerate()
        {
            builder.insert_entry(test, None, loc, "", vec![n as u8 + 1]);
        }
        builder.insert_entry(strict, None, "en-001", "", vec![2]);
        builder.insert_entry(likely, None, "", "", a.to_vec());
        builder.insert_entry(parents, None, "", "", b.to_vec());
        builder.finish().unwrap()
    };
    let mut wire = encode(&a, &b);
    for (id, table) in [("parents", &b), ("likely", &a)] {
        let start = wire.windows(table.len()).position(|w| w == table).unwrap();
        for i in 0..=table.len() {
            for bit in 0..9 {
                if bit < 8 && i == table.len() {
                    continue;
                }
                if !all
                    && !(id == "parents" && i == 38 && bit == 0
                        || id == "likely" && i == 281 && bit == 7)
                {
                    continue;
                }
                let cut;
                let blob = if bit < 8 {
                    wire[start + i] ^= 1 << bit;
                    &wire
                } else {
                    cut = if id == "parents" {
                        encode(&a, &b[..i])
                    } else {
                        encode(&a[..i], &b)
                    };
                    &cut
                };
                let provider = PostcardBlobProvider::from_bytes(blob).unwrap();
                for (t, entry) in [
                    ("en-AU", test),
                    ("sr-ME", test),
                    ("zh-TW", test),
                    ("en-AU", strict),
                ] {
                    let locale = t.parse().unwrap();
                    let mut req = DataRequest::default();
                    req.id = DataIdentifierBorrowed::for_locale(&locale);
                    let r = DynamicDataProvider::<BufferMarker>::load_data(&provider, entry, req);
                    println!(
                        "fallback {id} {i}.{bit} {t} strict={} {:?}",
                        entry.id == strict.id,
                        r.map(|r| (r.metadata.locale, r.payload.get().to_vec()))
                            .map_err(|e| e.kind)
                    );
                }
                if bit < 8 {
                    wire[start + i] ^= 1 << bit;
                }
            }
        }
    }
}
// Keep the random sequence platform independent. Every output contains
// the complete call so a failing line can become a direct regression.
struct Seq(u64);
impl Seq {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[(self.next() % v.len() as u64) as usize]
    }
}
fn generate(c: &mut IntlCatalogue, zones: &[&str], n: usize) {
    let mut s = Seq(0xc6af785ed67231a3);
    let locales = [
        "zh-Hant", "zh-TW", "zh-HK", "zh", "en", "es", "es-419", "pt-PT", "fr", "de-CH", "ar",
        "ar-SA", "ar-EG", "fa", "ps", "th", "en-AU", "en-US", "he", "ja", "ko", "hi", "sr-ME",
        "it", "ru", "bn", "ta", "ur", "und", "pl", "de", "tr",
    ];
    let styles = [Some(Short), Some(Medium), Some(Long), Some(Full), None];
    for i in 0..n {
        let t = s.pick(&locales);
        if i % 2 == 0 {
            let t = format!(
                "{}{}",
                t,
                s.pick(&[
                    "",
                    "",
                    "-u-nu-arab",
                    "-u-nu-arabext",
                    "-u-nu-latn",
                    "-u-nu-deva",
                    "-u-nu-hanidec",
                    "-u-nu-zzzz"
                ])
            );
            let style = match s.next() % 5 {
                0 => Decimal,
                1 => Percent,
                _ => money(
                    s.pick(&[
                        "USD", "GBP", "THB", "JPY", "EUR", "IRR", "ARS", "CHF", "EGP", "CNY",
                        "INR", "KWD", "XXX", "ZZZ",
                    ]),
                    s.pick(&[Symbol, NarrowSymbol, Code]),
                ),
            };
            let x = match s.next() % 5 {
                0 => f64::from_bits(s.next()),
                1 => s.pick(&[
                    0.,
                    0.005,
                    1.,
                    2.,
                    3.,
                    9.95,
                    10.,
                    11.,
                    99.5,
                    958.,
                    999.5,
                    9999.999,
                    999999999.,
                    999999999999.,
                ]),
                2 => ((s.next() % 20000000) as f64) / 1000.,
                _ => {
                    s.pick(&[9.949, 9.95, 9.99, 9.99999, 9.999999999, 10., 10.01])
                        * 10f64.powi((s.next() % 19) as i32 - 3)
                }
            };
            let x = if s.next() & 1 == 0 { x } else { -x };
            let o = NumberOptions {
                style,
                notation: s.pick(&[Standard, CompactLong, CompactShort]),
                use_grouping: s.next() & 1 == 0,
                min_fraction_digits: s.pick(&[None, None, None, Some(0), Some(2)]),
                max_fraction_digits: s.pick(&[None, None, None, Some(0), Some(2), Some(5)]),
            };
            println!("number {t} {o:?} {x:?} {:?}", c.format_number(&t, &o, x));
        } else {
            let tag = match s.next() % 6 {
                0 | 1 => format!(
                    "{}-u-{}-{}",
                    t,
                    s.pick(&["sd", "rg"]),
                    s.pick(&[
                        "thzzzz",
                        "thai",
                        "irzzzz",
                        "irabc",
                        "uszzzz",
                        "abc",
                        "afxyz",
                        "twabc",
                        "deva",
                        "gbeng",
                        "419abc",
                        "usaaaaa",
                        "tha-abc",
                        "usca-sd-irabc"
                    ])
                ),
                2 => s
                    .pick(&[
                        "he-u-ca-hebrew",
                        "en-u-ca-hebrew",
                        "zh-Hant-u-ca-roc",
                        "ar-u-nu-arab",
                        "en-u-hc-h11",
                        "en-u-hc-h23",
                        "zh-TW-u-hc-h12",
                        "fa-u-nu-latn",
                    ])
                    .to_owned(),
                _ => t.to_owned(),
            };
            let z = zones[(i / 2) % zones.len()];
            let ms = match s.next() % 5 {
                0 => (s.next() % 1200000000000000) as i64 - 600000000000000,
                1 => (s.next() % 10000000000000) as i64 - 8000000000000,
                2 => s.pick(&[
                    -62135596800000,
                    -2208988800000,
                    -1,
                    0,
                    1,
                    1700000000000,
                    4102444800000,
                ]),
                _ => (s.next() % 5500000000000) as i64 - 3000000000000,
            };
            let d = s.pick(&styles);
            let h = s.pick(&styles);
            date(c, &tag, d, h, z, ms);
        }
    }
}
fn main() {
    let root = std::path::PathBuf::from(std::env::var("INTL_WORK").unwrap()).join("data");
    let mode = std::env::args().nth(1).unwrap_or_default();
    let names = std::fs::read_to_string(root.join("zones.txt")).unwrap();
    let zones = names.lines().collect::<Vec<_>>();
    assert_eq!(zones.len(), 597);
    for (file, n) in [("pruned.bin", 300000), ("calendars.bin", 100000)] {
        println!("asset {file}");
        let mut c = IntlCatalogue::from_postcard(&std::fs::read(root.join(file)).unwrap()).unwrap();
        cases(&mut c);
        if mode == "all" || mode == "sample" {
            generate(&mut c, &zones, if mode == "sample" { 10000 } else { n });
        }
        if file == "pruned.bin" {
            fallback(c.provider(), mode == "all" || mode == "damage");
        }
    }
}
