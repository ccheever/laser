use super::*;
use delivery::{k, text};

#[cfg(test)]
const C_HEADER: &str = include_str!("../../../auth/include/exact_apple_auth.h");
#[cfg(test)]
const HOOKS: &str = include_str!("../../../auth/swift/Hooks.swift");
#[cfg(test)]
const EXAMPLE: &str = "\"com.example.app:/oauth\"";
pub(super) const START: &str = "_exact_apple_auth_start";

pub(super) fn prepare(
    manifest: &contract::Manifest,
    header: &mut String,
    sources: &mut Vec<PathBuf>,
) -> Result<Option<String>> {
    let auth = manifest.auth()?;
    let piece = |i| {
        text(|d| {
            k::at_auth_prepare(
                auth.is_some(),
                i,
                auth.as_ref().map_or(&[], |a| a.callback.as_bytes()),
                d,
            )
        })
    };
    let source = piece(1);
    if source.is_empty() {
        return Ok(None);
    }
    header.push_str(&piece(0));
    sources.push(root().join(source));
    Ok(Some(piece(2)))
}
pub(super) fn hooks(callback: &str) -> String {
    text(|d| k::at_auth_hooks(callback.as_bytes(), d))
}
pub(super) fn link(args: &mut Vec<String>, auth: bool, simulator: bool) -> Result<()> {
    delivery::append(args, |slot, archive, d| {
        k::at_auth_link(auth, simulator, slot, archive, d)
    })
}
