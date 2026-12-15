use exact_pkg_local_auth::*;
fn main() {
    println!("{}", serde_json::to_string(&schema()).unwrap());
    for bio in [
        BiometricStrength::None,
        BiometricStrength::WeakClass2,
        BiometricStrength::StrongClass3,
    ] {
        for pass in [false, true] {
            for env in [
                EvaluationEnvironment::Device,
                EvaluationEnvironment::Simulator,
            ] {
                let c = LocalAuthCapabilities::evaluate(bio, pass, env);
                println!(
                    "la_capable(strength: {},passcode: {pass},simulator: {})=={}",
                    bio as u32,
                    env == EvaluationEnvironment::Simulator,
                    c.can_protect_secrets
                );
            }
        }
    }
}
