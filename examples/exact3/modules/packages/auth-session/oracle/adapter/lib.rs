// Only the generated ABI module contains unsafe declarations.
mod k { include!(env!("K_BINDINGS")); }
pub mod native;
#[cfg(test)]
mod tests;
use exact_module_door::{CallContext, CallOrigin};
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use exact_pkg_local_server::{LocalServerError, LocalServerSession};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
pub const PACKAGE_ID: &str = "@exact/auth-session";
pub fn schema()->ModuleSchema {
    let mut bytes=vec![0;k::au_schema(&mut []).unwrap() as usize];
    assert_eq!(k::au_schema(&mut bytes).unwrap() as usize,bytes.len());
    serde_json::from_slice(&bytes).unwrap()
}
