// Relink only the faulted static library. The checkpoints contain RNG
// state, never answers. Invoke the original Rust on every regenerated input.
#![allow(dead_code)]
use serde_json::{Value, json};
include!("grammar.rs");
#[cfg(json_types)]
#[path = "json.rs"]
mod reference;
#[cfg(permissions)]
#[path = "permissions_ref.rs"]
mod reference;

#[cfg(json_types)]
#[path = "abi/json_types.rs"]
mod k;
#[cfg(permissions)]
#[path = "abi/permissions.rs"]
mod k;

fn main() {
    let states = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut checked = 0;
    #[cfg(permissions)]
    let (mut d, mut b, mut dst) = (vec![0; 16384], vec![0; 8192], vec![0; 8192]);
    for pair in states.chunks_exact(16) {
        #[cfg(json_types)]
        {
            let ty = Seed(u64::from_le_bytes(pair[..8].try_into().unwrap())).ty();
            assert_eq!(
                k::cli_is_json(ty.as_bytes()).unwrap(),
                reference::is_json(&json!(ty)),
                "is_json {checked} {ty:?}"
            );
            assert_eq!(
                k::cli_json_holds(ty.as_bytes()).unwrap(),
                reference::json_holds(&ty),
                "json_holds {checked} {ty:?}"
            );
        }
        #[cfg(permissions)]
        {
            let rows =
                permission_inputs(&mut Seed(u64::from_le_bytes(pair[8..].try_into().unwrap())));
            let src = serde_json::to_vec(&rows).unwrap();
            let why = reference::acyclic(&rows).err().unwrap_or_default();
            let n = k::cli_acyclic(&src, &mut d, &mut b, &mut dst).unwrap();
            assert_eq!(n, why.len() as i64, "permissions {checked} {rows:?}");
            assert_eq!(
                &dst[..n as usize],
                why.as_bytes(),
                "permissions {checked} {rows:?}"
            );
        }
        checked += 1;
    }
    println!("{checked}");
}
