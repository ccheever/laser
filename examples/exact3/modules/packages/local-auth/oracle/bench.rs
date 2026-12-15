use exact_pkg_local_auth::*;
use std::hint::black_box;
fn main() {
    let start = std::time::Instant::now();
    let mut checksum = 0;
    for i in 0..500000 {
        let bio = black_box(
            [
                BiometricStrength::None,
                BiometricStrength::WeakClass2,
                BiometricStrength::StrongClass3,
            ][i % 3],
        );
        let env = black_box(if i % 2 == 0 {
            EvaluationEnvironment::Simulator
        } else {
            EvaluationEnvironment::Device
        });
        let result = LocalAuthCapabilities::evaluate(bio, black_box(i % 4 < 2), env);
        checksum += black_box(result).can_protect_secrets as u64;
    }
    let elapsed = start.elapsed().as_nanos();
    println!("{elapsed} {checksum}");
}
