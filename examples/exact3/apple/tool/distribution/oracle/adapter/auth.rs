use super::*;
use delivery::{k, text};

#[cfg(test)]
const C_HEADER: &str = include_str!("../../../auth/include/exact_apple_auth.h");
#[cfg(test)]
const HOOKS: &str = include_str!("../../../auth/swift/Hooks.swift");
#[cfg(test)]
const EXAMPLE: &str = "\"com.example.app:/oauth\"";
pub(super) const START: &str = include_str!(concat!(env!("DIST_LIB"), "/auth-start.txt"));
include!(concat!(env!("DIST_LIB"), "/transport.rs"));

pub(super) fn prepare(
    manifest: &contract::Manifest,
    header: &mut String,
    sources: &mut Vec<PathBuf>,
) -> Result<Option<String>> {
    let auth = selection(&manifest.json)?;
    let (selected, _) = delivery::batch(|cuts, d| {
        k::at_auth_selection(
            auth.is_some(),
            auth.as_ref().map_or(&[], |a| a.as_bytes()),
            cuts,
            d,
        )
    })?;
    if selected.is_empty() {
        return Ok(None);
    }
    let [declarations, source, callback]: [String; 3] = selected.try_into().unwrap();
    header.push_str(&declarations);
    sources.push(root().join(source));
    Ok(Some(callback))
}
pub(super) fn hooks(callback: &str) -> String {
    const WINDOW: usize = 64 * 1024;
    if callback.len() <= WINDOW {
        return text(|d| k::at_auth_hooks(callback.as_bytes(), d));
    }
    let mut output = String::new();
    let mut rest = callback;
    while !rest.is_empty() {
        let (piece, tail) = rest.split_at(rest.floor_char_boundary(WINDOW));
        let mut span = [0; 2];
        let fragment = text(|d| {
            k::at_auth_fragment(
                rest.len() == callback.len(),
                tail.is_empty(),
                piece.as_bytes(),
                &mut span,
                d,
            )
        });
        output.push_str(&fragment[span[0] as usize..span[1] as usize]);
        rest = tail;
    }
    output
}
pub(super) fn link(args: &mut Vec<String>, auth: bool, simulator: bool) -> Result<()> {
    delivery::append(args, auth, simulator, k::at_auth_arguments)
}
