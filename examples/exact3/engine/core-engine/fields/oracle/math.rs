// The original no_std branch uses libm directly. Observe the same inputs
// and compare to the host functions without changing the returned values.
mod libm {
    pub fn floor(x: f64) -> f64 {
        let answer = exact_libm::floor(x);
        println!(
            "floor\t{}\t{}\t{}",
            x.to_bits(),
            answer.to_bits(),
            x.floor().to_bits()
        );
        answer
    }
    pub fn round(x: f64) -> f64 {
        let answer = exact_libm::round(x);
        println!(
            "round\t{}\t{}\t{}",
            x.to_bits(),
            answer.to_bits(),
            x.round().to_bits()
        );
        answer
    }
}
mod carried {
    use super::libm;
    include!(env!("CE_SANITIZE"));
}
fn main() {
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in input.lines().filter(|line| line.starts_with("range\t")) {
        let args: Vec<_> = row
            .split('\t')
            .skip(4)
            .map(|field| f64::from_bits(field.parse().unwrap()))
            .collect();
        let step = (args[3] != 0.0).then_some(args[3]);
        let result = carried::sanitize_range_value(args[1], args[2], step, args[0]);
        println!("range\t{}", result.to_bits());
    }
}
