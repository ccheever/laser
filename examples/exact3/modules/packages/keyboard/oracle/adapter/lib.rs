// Only the generated ABI module contains unsafe declarations.
mod k { include!(env!("K_BINDINGS")); }
pub mod native;
#[cfg(test)]
mod tests;
use exact_module_door::streams::{HostClockMode, LatestValueStream};
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
pub const PACKAGE_ID: &str = "@exact/keyboard";
pub fn schema()->ModuleSchema {
    let mut bytes=vec![0;k::kb_schema(&mut []).unwrap() as usize];
    assert_eq!(k::kb_schema(&mut bytes).unwrap() as usize,bytes.len());
    serde_json::from_slice(&bytes).unwrap()
}
