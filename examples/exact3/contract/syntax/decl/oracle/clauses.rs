fn main() {
    let mut data = vec![];
    let tests = std::fs::read_to_string("parse.rs").unwrap();
    let mut cases = 0;
    for line in tests.lines().filter(|l| !l.contains("{both}") && l.contains("mutation ") && l.contains("\"component A")) {
        let src = line.split_once("\"component A").unwrap().1.rsplit_once('"').unwrap().0;
        let src = format!("component A{}", src.replace("\\n", "\n").replace("\\\"", "\""));
        let _ = contract_syntax::parse(&src);
        cs_capture::capture_clauses(&src, &mut data);
        cases += 1;
    }
    assert!(cases >= 4);
    let mut seed = 1529u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sep = [" ", "\n", "\n  ", "\n    "][(seed >> 30) as usize];
        cs_capture::capture_clauses(&format!("x{sep}queue\n  then refreshes\n"), &mut data);
    }
    cs_capture::capture_clauses("", &mut data);
    let unique = data.chunks_exact(5).collect::<std::collections::BTreeSet<_>>();
    println!("{cases} harvested literals, {} windows, {} distinct", data.len()/5, unique.len());
    std::fs::write("clauses.bin", unique.into_iter().flatten().copied().collect::<Vec<_>>()).unwrap();
}
