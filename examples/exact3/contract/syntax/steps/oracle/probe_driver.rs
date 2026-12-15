fn main() {
    let mut n = 0;
    let mut run = |op, src: &str| {
        let want = observed::parser::steps_probe(src, op);
        let got = adapted::parser::steps_probe(src, op);
        assert_eq!(want, got, "op {op}: {src:?}");
        println!("{op} {src:?} {want}");
        n += 1;
    };
    for src in [
        "",
        "12",
        "\"s\"",
        "test \"x\"",
        "sound \"x\"",
        "-",
        "-0.1",
        "1.5",
        "x \"s\"",
        "test \"bad\"\n  expect state x in true false none\n  wrong",
        "font \"x\"\n  1 = \"y\"\n  2 = 3",
        "test \"x\"\n  expect state x == 3 + 2",
        "test \"z\"\n  perf\n    close\n  expect perf query users == 0",
    ] {
        for op in 0..6 {
            run(op, src)
        }
    }
    for line in std::fs::read_to_string("lines.txt").unwrap().lines() {
        run(0, line);
    }
    eprintln!("{n} private cursor probes");
}
