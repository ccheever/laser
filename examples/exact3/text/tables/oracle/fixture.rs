// Serialize the oracle's observable fields for an offline test of both
// UCD readers. This cannot establish conformance to the official UCD.
use exact_text_tables as r;
use std::{collections::BTreeSet, fmt::Write, fs};

fn runs<T: Eq>(name: &str, read: impl Fn(char) -> T, mut render: impl FnMut(T) -> Option<String>) {
    let mut data = format!("# reconstructed {name} {} \n", r::UNICODE_VERSION);
    if name == "LineBreak" {
        data.push_str("# @missing: 0000..10FFFF; XX\n# @missing: 0041..005A; ID\n");
    }
    if name == "DerivedCoreProperties" {
        data.push_str("0041 ; Alphabetic\n");
    }
    let mut chars = (0..0x110000).filter_map(char::from_u32).peekable();
    while let Some(first) = chars.next() {
        let value = read(first);
        let mut last = first;
        while let Some(c) = chars.next_if(|&c| c as u32 == last as u32 + 1 && read(c) == value) {
            last = c;
        }
        if let Some(text) = render(value) {
            write!(data, "{:04X}", first as u32).unwrap();
            if first != last {
                write!(data, "..{:04X}", last as u32).unwrap();
            }
            writeln!(data, " ; {text} # range").unwrap();
        }
    }
    fs::write(format!("{name}.txt"), data).unwrap();
}

fn main() {
    let mut aliases = BTreeSet::new();
    let mut alias = |prop, name: String| {
        aliases.insert(format!("{prop} ; {name} ; {name} ; alt{name}\n"));
        name
    };
    runs("LineBreak", r::line_break_class, |v| {
        Some(alias("lb", format!("{v:?}")))
    });
    runs("EastAsianWidth", r::east_asian_width, |v| {
        Some(alias("ea", format!("{v:?}")))
    });
    runs("DerivedBidiClass", r::bidi_class, |v| {
        Some(alias("bc", format!("{v:?}")))
    });
    runs("GraphemeBreakProperty", r::grapheme_break_class, |v| {
        Some(alias("GCB", format!("{v:?}")))
    });
    runs("DerivedCoreProperties", r::indic_conjunct_break, |v| {
        let name = alias("InCB", format!("{v:?}"));
        (name != "None").then(|| format!("InCB ; {name}"))
    });
    runs("Scripts", r::script, |v| {
        Some(alias("sc", format!("{v:?}")))
    });
    runs(
        "ScriptExtensions",
        |c| {
            let ext = r::script_extensions(c);
            (ext != [r::script(c)]).then_some(ext)
        },
        |ext| {
            ext.map(|values| {
                values
                    .iter()
                    .map(|v| format!("alt{}", alias("sc", format!("{v:?}"))))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        },
    );
    runs("emoji-data", r::is_extended_pictographic, |v| {
        v.then(|| "Extended_Pictographic".into())
    });
    runs(
        "DerivedGeneralCategory",
        |c| {
            if r::is_unassigned_cn(c) {
                "Cn"
            } else if r::is_pi_or_pf(c) {
                "Pi"
            } else if r::is_mn_or_mc(c) {
                "Mc"
            } else {
                "Lo"
            }
        },
        |v| (v != "Cn").then(|| v.into()),
    );
    runs("BidiBrackets", r::bidi_bracket, |v| {
        v.map(|(c, k)| {
            let kind = if k == r::BidiBracketType::Open {
                "o"
            } else {
                "c"
            };
            format!("{:04X} ; {kind}", c as u32)
        })
    });
    runs("BidiMirroring", r::bidi_mirroring_glyph, |v| {
        v.map(|c| format!("{:04X}", c as u32))
    });
    let mut text = String::from("# reconstructed aliases 18.0.0\n");
    text.extend(aliases);
    fs::write("PropertyValueAliases.txt", text).unwrap();
}
