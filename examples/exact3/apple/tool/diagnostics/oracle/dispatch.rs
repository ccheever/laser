// Run the original operation body with build callbacks recording their
// received arguments. Never enter Xcode for generated successful jobs.
mod exact_apple_tool {
    pub use ::exact_apple_tool::{
        envelope, envelope_of, launch, qualify, run, strings, Failure, Result,
    };
    pub mod build {
        pub use ::exact_apple_tool::build::{
            dev_host, prebuild, prebuild_host, prebuild_ibex_carrier, Options,
        };
        use ::exact_apple_tool::Result;
        use exact_op::Outcome;
        use serde_json::{json, Value};
        use std::path::Path;
        fn flags(o: Options) -> u8 {
            u8::from(o.simulator) + 2 * u8::from(o.development) + 4 * u8::from(o.reference)
        }
        macro_rules! record {
            ($name:ident) => {
                pub fn $name(o: Options) -> Result<Value> {
                    Ok(json!([stringify!($name), flags(o), null, null]))
                }
            };
            ($name:ident,app) => {
                pub fn $name(o: Options, n: &str) -> Result<Value> {
                    Ok(json!([stringify!($name), flags(o), n, null]))
                }
            };
            ($name:ident,path) => {
                pub fn $name(o: Options, n: &str, p: &Path) -> Result<Value> {
                    Ok(json!([stringify!($name), flags(o), n, p]))
                }
            };
        }
        record!(build);
        record!(build_core);
        record!(build_core_seed);
        record!(build_tier2);
        record!(build_app, app);
        record!(build_app_core, app);
        record!(build_app_core_seed, app);
        record!(build_app_from, path);
        record!(build_app_core_from, path);
        pub fn outcome(product: &Value) -> Result<Outcome> {
            Ok(Outcome::new(product.clone(), ""))
        }
    }
}
include!("../src/main.rs");
pub fn observe(a: &[String]) -> serde_json::Value {
    operation(a).unwrap().result
}
