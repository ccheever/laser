use crate::{k, BundleContribution};

pub fn assemble_android_manifest<'a>(
    base: &str,
    contributions: impl IntoIterator<Item = &'a BundleContribution>,
) -> Result<String, String> {
    k::call(k::ms_assemble_android_manifest, &k::wire::manifest(base, contributions))
}
