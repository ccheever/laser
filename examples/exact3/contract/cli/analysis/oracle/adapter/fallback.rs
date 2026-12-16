// Substitution controls are compiled only for isolated probe binaries.
pub fn restore(names: &[&str]) -> bool {
    let Ok(name) = std::env::var("CLI_ANALYSIS_RUST") else {return false};
    if !names.contains(&name.as_str()) {return false;}
    observe(&format!("stock_{name}"));
    true
}
