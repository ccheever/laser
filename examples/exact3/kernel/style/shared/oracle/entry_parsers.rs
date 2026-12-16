use exact_kernel_style::{
    corner::{self, CornerShape},
    style::{
        self,
        space::{self, RotateAxis},
        stroke,
        symbols::SymbolPalette,
        BackdropFilter, BoxShadows, TextShadow,
    },
};
fn parse(kind: usize, s: &str) -> Option<u32> {
    Some(match kind {
        0 => BoxShadows::parse(s)?.shadows().len() as u32,
        1 => u32::from(TextShadow::parse(s)?.shadow().is_some()),
        2 => space::rotate(s)?.1.to_bits(),
        3 => RotateAxis::parse(s)?.0[2].to_bits(),
        4 => u32::from(CornerShape::parse(s)?.is_round()),
        5 => BackdropFilter::parse(s)?.0.len() as u32,
        6 => SymbolPalette::parse(s)?.0.len() as u32,
        7 => stroke::parse(s).ok()?.0.to_bits(),
        _ => unreachable!(),
    })
}
fn main() {
    let groups = [
        [
            "none",
            "1px 2px red",
            "inset 1px 2px 3px 4px #456",
            "1px 2px red, 3px 4px blue",
            "1px red",
            "1px 2px -1px red",
        ],
        [
            "none",
            "1px 2px",
            "1px 2px #abc",
            "1px 2px 3px currentColor",
            "1px",
            "1px 2px,3px 4px",
        ],
        ["90deg", "x 0.5turn", "1 2 3 20deg", "-15deg y", "0", "spin"],
        ["x", "y", "-10deg", "0 0 -1", "1 2 3", "invalid"],
        [
            "round",
            "bevel",
            "scoop squircle",
            "superellipse(1)",
            "invalid",
            "round round round round round",
        ],
        [
            "none",
            "blur(2px)",
            "saturate(20%)",
            "blur(2px) saturate(0.2)",
            "blur(1px) blur(4px)",
            "opacity(1)",
        ],
        [
            "none",
            "red",
            "red blue",
            "red #abc blue",
            "red red red red",
            "unknown",
        ],
        [
            "2px red",
            "0",
            "#000 3px",
            "1px currentcolor",
            "-1px blue",
            "red",
        ],
    ];
    for s in groups[5] {
        assert_eq!(parse(5, s), None);
    }
    let before: Vec<_> = groups
        .iter()
        .enumerate()
        .flat_map(|(i, g)| g.iter().map(move |s| parse(i, s)))
        .collect();
    style::link_shadows();
    space::link();
    corner::link();
    style::link_backdrop_filter();
    style::link_symbol_palette();
    style::link_text_stroke();
    for (kind, g) in groups.iter().enumerate() {
        for (j, s) in g.iter().enumerate() {
            let output = parse(kind, s);
            if kind != 5 {
                assert_eq!(before[kind * 6 + j], output);
            }
            print!("{kind:02x}{j:02x}{:02x}", u8::from(output.is_some()));
            for b in output
                .unwrap_or(0)
                .to_le_bytes()
                .into_iter()
                .chain(s.bytes())
            {
                print!("{b:02x}")
            }
            println!();
        }
    }
}
