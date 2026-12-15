use exact_kernel_style::style::grid::{ks_ident, ks_words, GridPlacement};
use laser_style as k;

fn main() {
    let atoms = [
        "", "1", "0", "a", "-", "+", "\\", "/", "*", " ", "\n", "\0", ".", "e", "\r", "9", "初",
        "span",
    ];
    let mut pair = [0; 8];
    let mut names = [0; 80];
    let mut dst = [0; 128];
    let mut s = String::with_capacity(32);
    let n = atoms.len().pow(5);
    let mut accepted = 0;
    for i in 0..n {
        s.clear();
        let mut j = i;
        for _ in 0..5 {
            s.push_str(atoms[j % atoms.len()]);
            j /= atoms.len();
        }
        let bytes = s.as_bytes();
        let stock = GridPlacement::parse(&s);
        let ok = k::ks_grid_placement(bytes, &mut names, &mut pair).unwrap();
        assert_eq!(ok, stock.is_some(), "placement {i} {s:?}");
        if let Some(value) = stock {
            accepted += 1;
            let name =
                |i: usize| &names[pair[i + 2] as usize..(pair[i + 2] + pair[i + 3]) as usize];
            let len = k::ks_grid_css(
                pair[0],
                pair[1],
                pair[4],
                pair[5],
                name(0),
                name(4),
                &mut dst,
            )
            .unwrap() as usize;
            assert_eq!(value.css().as_bytes(), &dst[..len], "output {i} {s:?}");
        }
        for (mode, expected) in ks_words(&s).into_iter().enumerate() {
            assert_eq!(
                expected,
                k::ks_grid_words(bytes, mode as u32, &mut names).unwrap(),
                "words {mode} {i} {s:?}"
            );
        }
        let (expected, encoded) = ks_ident(&s);
        assert_eq!(
            expected,
            k::ks_grid_ident(bytes).unwrap(),
            "ident {i} {s:?}"
        );
        let len = k::ks_grid_identifier(bytes, &mut dst).unwrap() as usize;
        assert_eq!(encoded.as_bytes(), &dst[..len], "identifier {i} {s:?}");
    }
    println!("{n} sequences, {accepted} placements");
}
