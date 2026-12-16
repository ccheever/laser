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
    let (selected, _) = delivery::batch(|cuts, d| {
        k::at_auth_selection(
            auth.is_some(),
            auth.as_ref().map_or(&[], |a| a.callback.as_bytes()),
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
    text(|d| k::at_auth_hooks(callback.as_bytes(), d))
}
pub(super) fn link(args: &mut Vec<String>, auth: bool, simulator: bool) -> Result<()> {
    delivery::append(args, auth, simulator, k::at_auth_arguments)
}
