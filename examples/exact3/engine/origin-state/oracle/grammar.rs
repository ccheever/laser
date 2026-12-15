// One line per reproducible trial. Run the same harness against both crates.
// Rerun with a single decimal index to print that trial's full inputs.
use exact_origin_state::time::*;
use exact_plan::{builder::PlanBuilder, TypeKind, Value};
use std::io::{BufWriter, Write};

struct Rng(u64);
impl Rng {
    fn bits(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, n: usize) -> usize {
        self.bits() as usize % n
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.n(xs.len())]
    }
    fn text(&mut self) -> String {
        match self.n(6) {
            0 => "a".repeat(60 + self.n(11)),
            1 => char::from_u32(self.n(0x110000) as u32)
                .unwrap_or('𐍈')
                .to_string(),
            _ => (0..self.n(15))
                .map(|_| {
                    self.pick(&[
                        "Z",
                        "i",
                        "9",
                        "/",
                        "-",
                        "_",
                        "+",
                        ".",
                        "@",
                        "0",
                        " ",
                        "\0",
                        "\x01",
                        "\n",
                        "\t",
                        "\r",
                        "'",
                        "\"",
                        "\\",
                        "é",
                        "中",
                        "🙂",
                        "\u{301}",
                        "\u{200d}",
                        "\u{202e}",
                        "\u{10ffff}",
                    ])
                })
                .collect(),
        }
    }
    fn decimal(&mut self) -> String {
        match self.n(8) {
            0 => self.text(),
            1 => self
                .pick(&[
                    "NaN",
                    "-NaN",
                    "inf",
                    "-Inf",
                    "Infinity",
                    "0x1",
                    "١",
                    "-0",
                    "0",
                    "4294967294",
                    "4294967295",
                    "4294967296",
                    "1e309",
                    "2e-324",
                    "5e-324",
                    "1e-999999",
                ])
                .into(),
            2 => (self.bits() as u32).to_string(),
            3 => format!("{}{}", "0".repeat(self.n(400)), self.bits() as u32),
            _ => {
                let mut s = self.pick(&["", "+", "-", " ", ""]).to_string();
                for _ in 0..self.n(23) {
                    s.push((b'0' + self.n(10) as u8) as char);
                }
                s.push_str(self.pick(&["", ".", ".0", ".1234567890123456789", ".5", ""]));
                s.push_str(self.pick(&["", "e", "e+", "e-", "E", "E-", ""]));
                if self.n(2) == 0 {
                    s.push_str(&self.n(410).to_string());
                }
                s.push_str(self.pick(&["", "", "", "", "\0", " ", "_", "!"]));
                s
            }
        }
    }
    fn env(&mut self) -> Option<String> {
        match self.n(7) {
            0 | 1 => None,
            2 => Some(String::new()),
            3 => Some(self.text()),
            _ => Some(format!(
                "{}{}{}{}{}",
                self.pick(&["", "C", "POSIX", "EN", "fr", "ar", "zh", "a\x01", "🍎", "sr"]),
                self.pick(&["_", "-", "", "__", "_US_"]),
                self.pick(&["", "az", "021", "é", "Ab", "TW"]),
                self.pick(&["", ".", ".UTF-8", ".@", "..x"]),
                self.pick(&["", "@latin", "@cyrillic", "@euro", "@LATIN", "@latin@x"])
            )),
        }
    }
    fn num(&mut self) -> f64 {
        if self.n(2) == 0 {
            return f64::from_bits(self.bits());
        }
        let adjacent = f64::from_bits(1080f64.to_bits() + 1);
        [
            0.,
            -0.,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1080.,
            -1080.,
            adjacent,
            -adjacent,
            MAX_CLOCK_MS,
            MAX_CLOCK_MS + 1.,
            4294967295.,
            4294967296.,
            f64::from_bits(1),
            -f64::from_bits(1),
            1.5,
        ][self.n(16)]
    }
}
fn bits(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn field(v: Option<Value>) -> Option<Result<u64, String>> {
    v.map(|v| match v {
        Value::Number(x) => Ok(bits(x)),
        _ => Err(v.as_str().unwrap().into()),
    })
}
fn main() {
    let one = std::env::args().nth(1).map(|s| s.parse::<u64>().unwrap());
    let mut out = BufWriter::new(std::io::stdout().lock());
    for i in one.map_or(0..1_000_000, |n| n..n + 1) {
        let mut r = Rng(0xc15a_7b0d_d3f5_7a11 ^ i.wrapping_mul(0x9e3779b97f4a7c15));
        let input = r.decimal();
        let vars = [r.env(), r.env(), r.env(), r.env()];
        let number = r.decimal();
        let mut p = Place {
            locale: "en-US".into(),
            time_zone: "Etc/GMT+2".into(),
            format_locale: "fr".into(),
            seed: r.num(),
        };
        match r.n(5) {
            0 => p.locale = r.text(),
            1 => p.time_zone = r.text(),
            2 => p.format_locale = r.text(),
            3 => p.format_locale.clear(),
            _ => {}
        }
        let mut launch = format!("{}\0{}\0{}", p.locale, p.time_zone, number);
        if r.n(5) != 0 {
            launch.push('\0');
            launch.push_str(&p.format_locale);
        }
        match r.n(8) {
            0 => launch = r.text(),
            1 => launch.push_str("\0ignored\0"),
            2 => launch = launch.replace('\0', ","),
            _ => {}
        }
        let wall = WallTime {
            epoch_at_zero: r.num(),
            utc_offset: r.num(),
        };
        let name = if i % 8 == 7 {
            r.text()
        } else {
            [
                "epochAtZero",
                "utcOffset",
                "formatLocale",
                "timeZone",
                "locale",
                "seed",
                "resolvedLocale",
            ][i as usize % 8]
                .into()
        };
        let source = if i % 4 == 0 {
            "exactTime".into()
        } else {
            r.text()
        };
        if one.is_some() {
            eprintln!("{i}: {input:?} {vars:?} {p:?} {launch:?} {wall:?} {name:?} {source:?}");
        }
        let mut b = PlanBuilder::new(0, 0);
        let ty = b.primitive(TypeKind::Number);
        b.resource("clock", &source, &[], ty, None);
        let seed = agent_seed(Some(input)).map(bits);
        let localized = posix_locales(|s| {
            vars[match s {
                "LC_ALL" => 0,
                "LC_MESSAGES" => 1,
                "LC_TIME" => 2,
                "LANG" => 3,
                _ => panic!(),
            }]
            .clone()
        });
        let launched = Place::launched(&launch)
            .map(|v| (v.locale, v.time_zone, bits(v.seed), v.format_locale));
        writeln!(
            out,
            "{i} {seed:?} {localized:?} {launched:?} {:?} {:?} {:?} {:?} {}",
            p.validate(),
            field(p.field(&name)),
            wall.validate(),
            field(wall.field(&name)),
            reads_wall_clock(b.plan())
        )
        .unwrap();
    }
}
