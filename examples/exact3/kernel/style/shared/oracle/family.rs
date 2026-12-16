use exact_kernel_style::style::theme::{
    typeface::{entry, family_key_of},
    Kind,
};
fn main() {
    let stacks = [
        ("system-ui, Georgia", 0u16),
        ("serif", 1),
        ("'SERIF'", 65535),
        ("A  B", 2),
        ("Inter, Sans-serif", 99),
        ("\"a,b\", serif", 14),
        ("TëST", 510),
    ];
    for (i, (kind, s)) in [
        (Kind::Type, "  600 1rem \"Inter\", sans-serif  "),
        (
            Kind::Type,
            "italic 65535 2px/1.25  -Apple-System, 'GEORGIA'",
        ),
        (Kind::Type, "700 italic -exact-body/20px   serif  "),
        (Kind::Type, " 1em "),
        (Kind::Type, "italic 12px/15px\t\"Serif\""),
        (Kind::Type, "13px unknown"),
        (Kind::Type, "  123   "),
        (Kind::Type, "12px 'a,b', serif"),
        (Kind::Type, "\u{2002}24px\u{2002}TëST\u{2002}"),
        (Kind::Type, "2PX     A  B"),
        (Kind::Type, "1em A B"),
        (Kind::Family, " SeRiF "),
        (Kind::Family, "'serif'"),
        (Kind::Family, "-apple-system,Georgia"),
        (Kind::Family, "  \"A,B\", serif  "),
        (Kind::Family, " 'A  B' "),
        (Kind::Family, "A B"),
        (Kind::Family, "\u{a0}tëST\u{a0}"),
        (Kind::Family, "INTER ,\tSANS-SERIF"),
        (Kind::Family, ""),
        (Kind::Family, "serif,"),
        (Kind::Number, "   001   "),
        (Kind::Color, " "),
        (Kind::BoxShadow, ""),
    ]
    .into_iter()
    .enumerate()
    {
        let out = entry(kind, s, |f| {
            let k = family_key_of(f);
            stacks
                .iter()
                .find_map(|(t, id)| (k == family_key_of(t)).then_some(*id))
        });
        print!(
            "{i:02x}{:02x}{:02x}{:02x}",
            kind as u8,
            s.len(),
            out.as_ref().map_or(255, |x| x.len())
        );
        for x in s.bytes().chain(out.as_deref().unwrap_or_default().bytes()) {
            print!("{x:02x}")
        }
        println!();
    }
}
