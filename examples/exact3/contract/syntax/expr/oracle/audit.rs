// Exercise public parse error selection alongside private parser state.
fn main() {
    let mut total = 0;
    let mut failed = 0;
    for line in include_str!("audit.txt").lines() {
        let mut fields = line.splitn(3, ' ');
        let mode = fields.next().unwrap();
        let seed = fields.next().unwrap().parse().unwrap();
        let input = fields.next().unwrap().replace("\\n", "\n");
        let (expected, actual) = if mode == "parse" {
            (
                format!("{:?}", capture::parse(&input)),
                format!("{:?}", trial::parse(&input)),
            )
        } else {
            (
                capture::parser::probes::run(mode, &input, 1, seed).unwrap(),
                trial::parser::probes::run(mode, &input, 1, seed).unwrap(),
            )
        };
        total += 1;
        if expected != actual {
            eprintln!("mismatch {line}\nRust {expected}\nK {actual}");
            failed += 1;
        }
    }
    assert_eq!(failed, 0, "{failed} of {total} regressions differed");
    println!("{total} audit comparisons");
}
