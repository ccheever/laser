// Only the generated ABI module contains unsafe declarations.
mod k { include!(env!("K_BINDINGS")); }
pub mod native;
#[cfg(test)]
mod tests;
use exact_module_door::{CallContext, CallOrigin};
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use exact_secrets::desktop::{DesktopSecretStore, OsCredentialBackend, SecretStoreError};
use serde::{Deserialize, Serialize};
use serde_json::json;
pub const PACKAGE_ID: &str = "@exact/local-auth";
pub fn schema()->ModuleSchema {
    let mut bytes=vec![0;k::la_schema(&mut []).unwrap() as usize];
    assert_eq!(k::la_schema(&mut bytes).unwrap() as usize,bytes.len());
    serde_json::from_slice(&bytes).unwrap()
}
