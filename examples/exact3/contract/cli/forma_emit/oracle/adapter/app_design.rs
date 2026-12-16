// The public loader already collapses absent and empty, and reports
// unreadable and refused as failed. Both failure forms retain roots as supplied.
pub fn app_completion(app: &contract::forma_params::AppParams) -> Vec<u8> {
    [
        1_u32,
        3 * u32::from(app.failed),
        u32::from(!app.tokens.is_empty()),
        u32::from(!app.library.is_empty()),
        u32::from(!app.identities.is_empty()),
        u32::from(!app.files.is_empty()),
        u32::from(!app.paths.is_empty()),
        u32::from(!app.packages.is_empty()),
        u32::from(app.inline),
        u32::from(!app.package_roots.is_empty()),
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect()
}
