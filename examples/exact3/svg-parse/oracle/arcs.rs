//! Standalone host probe. Keep stdout independent of the platform name for diff.
use exact_svg_parse as r;
mod rows;

#[cfg(compare_k)]
mod k {
    include!(concat!(env!("D"), "/abi/svg.rs"));
}

fn main() {
    #[cfg(compare_k)]
    let (mut counts, mut coordinates) = (0, 0);
    for text in include_str!("arcs.txt").lines() {
        let (path, ends) = r::parse_d_commands(text);
        let expected = rows::segments(&path);
        println!("{text} {ends:?} {expected:08x?}");
        #[cfg(compare_k)]
        {
            let mut rows = [0; 7 * 8];
            let mut commands = [0; 9 * 8];
            let p = k::svg_parse_d(text.as_bytes(), &mut rows, &mut commands).unwrap();
            assert!(p.whole && !p.full);
            let actual = &rows[..7 * p.segments as usize];
            let marks: Vec<_> = commands[..9 * p.commands as usize]
                .chunks_exact(9)
                .map(|c| c[8] as usize)
                .collect();
            if ends != marks || actual.len() != expected.len() {
                counts += 1;
            } else if actual != expected {
                coordinates += 1;
            } else {
                continue;
            }
            eprintln!("FAIL arc {text} K {marks:?} {actual:08x?}");
        }
    }
    #[cfg(compare_k)]
    {
        eprintln!("audit arcs: {counts} count, {coordinates} coordinate differences");
        if counts + coordinates > 0 {
            std::process::exit(1);
        }
    }
}
