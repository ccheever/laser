// One call to each adapter binding. A zero result from either must differ.
use exact_layout::AuthoredPercentage;
fn main() {
    let value: AuthoredPercentage = "-12.345e+2".parse().unwrap();
    println!("{:016x}", value.fraction().to_bits());
}
