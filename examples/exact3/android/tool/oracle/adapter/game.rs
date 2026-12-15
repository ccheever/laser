pub(crate) fn shader_bundle(name: &str, bytes: &[u8]) -> Result<()> {
    if crate::ffi::at_shader(bytes).unwrap() {
        Ok(())
    } else {
        Err(format!("{name} is not a baked Vulkan bundle (a shader key table, then a Vulkan manifest); rebake it"))
    }
}
pub(crate) fn asset_bundle(name: &str, bytes: &[u8]) -> Result<()> {
    if crate::ffi::at_asset(bytes).unwrap() {
        Ok(())
    } else {
        Err(format!(
            "{name} is not a valid EXASBND1 multi-family asset bundle; rebake it"
        ))
    }
}
pub(crate) fn signer(certificates: &str) -> Result<String> {
    let span = crate::ffi::at_signer(certificates.as_bytes()).unwrap();
    let a = (span >> 32) as usize;
    let b = span as u32 as usize;
    if a > b {
        return Err(format!(
            "the game APK must name one signer certificate; sign it with apksigner: {certificates}"
        ));
    }
    Ok(certificates[a..b].to_owned())
}
