// Scratch adapter for the default serde interface. Rebox the K events in
// the crate's owned data types so its downstream serde visitors can run.
use crate::de::{DeArray, DeFloat, DeInteger, DeTable, DeValue, Error};
use crate::Spanned;
use toml_datetime::{Date, Datetime, Offset, Time};

pub fn position(input: &[u8], index: usize) -> (usize, usize) {
    let p = kffi::base_toml_position(input, index.try_into().unwrap()).unwrap();
    ((p >> 32) as usize, p as u32 as usize)
}

pub fn context(input: &str, span: core::ops::Range<usize>) -> String {
    let mut output = vec![0; 3 * input.len() + 128];
    let n = kffi::base_toml_context(
        input.as_bytes(), span.start.try_into().unwrap(), span.len().try_into().unwrap(),
        &mut output,
    ).unwrap();
    assert!(n as usize <= output.len());
    output.truncate(n as usize);
    String::from_utf8(output).unwrap()
}

fn calendar(r: &[u32]) -> Datetime {
    let t = r[8];
    let sec = (t >> 11) & 127;
    Datetime {
        date: (r[0] != 11).then_some(Date {
            year: (r[7] >> 16) as u16,
            month: (r[7] >> 8) as u8,
            day: r[7] as u8,
        }),
        time: (r[0] != 10).then_some(Time {
            hour: (t & 31) as u8,
            minute: ((t >> 5) & 63) as u8,
            second: sec.checked_sub(1).map(|x| x as u8),
            nanosecond: r[9].checked_sub(1),
        }),
        offset: match t >> 30 {
            1 => Some(Offset::Z),
            2 => Some(Offset::Custom {
                minutes: ((t >> 18) & 4095) as i16 - 1440,
            }),
            _ => None,
        },
    }
}

struct Tape<'a> {
    words: &'a [u32],
    text: &'a [u8],
}

impl Tape<'_> {
    fn string(&self, at: u32, len: u32) -> String {
        std::str::from_utf8(&self.text[at as usize..(at + len) as usize])
            .unwrap()
            .to_owned()
    }
    // DeInteger and DeFloat expose text as well as numeric conversion.
    // Keep these paths separate so serde never has to parse the display.
    fn number_text(&self, node: u32) -> String {
        let mut buf = [0; 352];
        let len = kffi::base_toml_render(self.words, self.text, node, false, &mut buf).unwrap();
        assert!(len > 0);
        String::from_utf8(buf[..len as usize].to_vec()).unwrap()
    }

    fn value<'i>(&self, node: u32) -> Spanned<DeValue<'i>> {
        let r = &self.words[node as usize..];
        let bits = r[8] as u64 | ((r[9] as u64) << 32);
        let children = std::iter::successors(Some(r[10]), |&n| Some(self.words[n as usize + 11]))
            .take_while(|&n| n != 0);
        let value = match r[0] {
            1..=4 => {
                let mut table = DeTable::new();
                for n in children {
                    let key = &self.words[n as usize..];
                    let name = self.string(key[2], key[4]);
                    table.insert(
                        Spanned::new(key[2] as usize..key[3] as usize, name.into()),
                        self.value(n),
                    );
                }
                DeValue::Table(table)
            }
            5 | 6 => {
                let mut a = DeArray::new();
                for n in children {
                    a.push(self.value(n))
                }
                DeValue::Array(a)
            }
            7 => DeValue::Integer(DeInteger {
                inner: self.number_text(node).into(),
                radix: 10,
                k_bits: Some(bits),
            }),
            8 => DeValue::Float(DeFloat {
                inner: self.number_text(node).into(),
                k_bits: Some(bits),
            }),
            9 => DeValue::Boolean(bits != 0),
            10..=13 => DeValue::Datetime(calendar(r)),
            14 => DeValue::String(self.string(r[5], r[7]).into()),
            _ => unreachable!(),
        };
        Spanned::new(r[5] as usize..r[6] as usize, value)
    }
}

pub fn parse(input: &str) -> Result<Spanned<DeTable<'_>>, Error> {
    let mut words = vec![0; 16 * (input.len() + 2)];
    let mut text = vec![0; input.len()];
    let used = kffi::base_toml_sorted(input.as_bytes(), &mut words, &mut text).unwrap();
    if used < 0 {
        let pos = (-1 - used) as usize;
        let mut output = vec![0; input.len() + 512];
        let len = kffi::base_toml_diagnostic(input.as_bytes(), &words, false, &mut output).unwrap();
        output.truncate(len as usize);
        let mut err = Error::custom(
            String::from_utf8(output).unwrap(),
            (pos <= input.len()).then_some(pos..pos + words[2] as usize),
        );
        err.set_input(Some(input));
        return Err(err);
    }
    let tape = Tape {
        words: &words[..used as usize],
        text: &text,
    };
    let DeValue::Table(root) = tape.value(0).into_inner() else {
        unreachable!()
    };
    Ok(Spanned::new(0..0, root))
}

#[test]
fn sorted_conversion_start() {
    for (input, start) in [
        ("b=0x\na=0x", 7),
        ("b=1e999\na=1e999", 10),
        ("[b]\nx=1e999\n[a]\nx=1e999", 18),
        ("b=1e999\na=", 10),
    ] {
        let error = crate::from_str::<crate::Value>(input).unwrap_err();
        assert_eq!(error.span().unwrap().start, start);
        if input.starts_with("b=0x") {
            assert_eq!(error.message(), "integer number overflowed");
            assert_eq!(error.span(), Some(7..9));
        }
    }
}

#[test]
fn reference_diagnostics() {
    let errors: &[(&str, Option<std::ops::Range<usize>>, &str, &str)] =
        include!("diagnostics.rs");
    assert!(errors.iter().any(|e| e.0 == "a=1e999\na.b=1"));
    for (doc, span, message, display) in errors {
        for error in [
            doc.parse::<crate::Table>().unwrap_err(),
            crate::from_str::<crate::Value>(doc).unwrap_err(),
        ] {
            assert_eq!(error.span().as_ref(), span.as_ref(), "{doc:?}");
            assert_eq!(error.message(), *message, "{doc:?}");
            assert_eq!(error.to_string(), *display, "{doc:?}");
        }
    }
}

#[test]
fn numeric_extensions() {
    for (doc, kind, start) in [
        ("a=1e999\na.b=1", "float", 8),
        ("a=1e999\n[a.b]", "float", 9),
        ("a=0x\na.b=1", "integer", 5),
    ] {
        let err = doc.parse::<crate::Table>().unwrap_err();
        assert_eq!(err.span(), Some(start..start + 1));
        assert_eq!(err.message(), format!("cannot extend value of type {kind} with a dotted key"));
    }
}

#[test]
fn parsed_table_values() {
    let table = "z=[true, false]\n[a]\nb=17\nx=-0.0".parse::<crate::Table>().unwrap();
    assert_eq!(table["a"]["b"].as_integer(), Some(17));
    assert_eq!(table["a"]["x"].as_float().unwrap().to_bits(), (-0.0_f64).to_bits());
    assert_eq!(table["z"][1].as_bool(), Some(false));
}

#[test]
fn numeric_payloads() {
    let input = "m=-9223372036854775808\nx=0x7fff_ffff_ffff_ffff\nf=5e-324\nz=-0.0\nn=-nan";
    let table = input.parse::<crate::Table>().unwrap();
    assert_eq!(table["m"].as_integer(), Some(i64::MIN));
    assert_eq!(table["x"].as_integer(), Some(i64::MAX));
    assert_eq!(table["f"].as_float().unwrap().to_bits(), 1);
    assert_eq!(table["z"].as_float().unwrap().to_bits(), (-0.0_f64).to_bits());
    assert!(table["n"].as_float().unwrap().is_nan());

    // Exercise the actual numeric accessors after removing their text.
    let root = parse(input).unwrap().into_inner();
    for (key, item) in root.iter() {
        match item.get_ref().clone() {
            DeValue::Integer(mut v) => {
                v.inner = "".into();
                assert_eq!(v.to_i64(), table[key.get_ref().as_ref()].as_integer());
            }
            DeValue::Float(mut v) => {
                v.inner = "".into();
                let n = v.to_f64().unwrap();
                let expected = table[key.get_ref().as_ref()].as_float().unwrap();
                if expected.is_nan() {
                    assert!(n.is_nan());
                } else {
                    assert_eq!(n.to_bits(), expected.to_bits());
                }
            }
            _ => unreachable!(),
        }
    }
}
